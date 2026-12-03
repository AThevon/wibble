//! The system calls behind a sample: Mach's processor and memory counters,
//! `sysctl`, `NSProcessInfo` for the warmth, and libproc for the processor
//! time of each process. None of them needs a permission; libproc only
//! answers for the user's own processes, which are the apps they know.
//! Called on the watcher's thread, never from `poll`.

use std::collections::HashMap;
use std::ffi::{CString, c_char, c_void};
use std::mem::{MaybeUninit, size_of};
use std::ptr::NonNull;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use objc2::rc::autoreleasepool;
use objc2_core_foundation::{CFDictionary, CFNumber, CFRetained, CFString, CFType};
use objc2_foundation::NSProcessInfo;

use super::read::{self, Flow, Memory, Pages, Power, Sample, Thermal, Ticks};
use crate::modules::battery;
use crate::modules::network;

/// How many apps a sample names.
const TOP: usize = 3;
/// `PROC_PIDPATHINFO_MAXSIZE`.
const PATH_MAX: usize = 4096;

#[repr(C)]
#[derive(Default)]
struct Timebase {
    numer: u32,
    denom: u32,
}

unsafe extern "C" {
    fn mach_host_self() -> libc::mach_port_t;
    /// This task's port (what `mach_task_self()` reads).
    static mach_task_self_: libc::mach_port_t;
    fn mach_timebase_info(info: *mut Timebase) -> libc::c_int;
    fn host_processor_info(
        host: libc::mach_port_t,
        flavor: libc::c_int,
        count: *mut libc::natural_t,
        info: *mut *mut libc::c_int,
        info_count: *mut libc::mach_msg_type_number_t,
    ) -> libc::kern_return_t;
}

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    /// A matching dictionary (+1), consumed by the next call.
    fn IOServiceMatching(name: *const c_char) -> *mut c_void;
    fn IOServiceGetMatchingServices(main_port: u32, matching: *mut c_void, found: *mut u32) -> i32;
    fn IOIteratorNext(iterator: u32) -> u32;
    /// One property of a registry entry (+1).
    fn IORegistryEntryCreateCFProperty(
        entry: u32,
        key: *const c_void,
        allocator: *const c_void,
        options: u32,
    ) -> *const c_void;
    fn IOObjectRelease(object: u32) -> i32;
}

/// `PROCESSOR_CPU_LOAD_INFO`, and the ticks it gives each core.
const CPU_LOAD: libc::c_int = 2;
const CPU_STATES: usize = 4;

/// What a probe reads besides the processor and the memory, shared with
/// its thread: changed by the module as the user turns them on and off,
/// and as its panel opens and closes.
#[derive(Debug, Default)]
pub(crate) struct Asked {
    /// Name the busiest apps.
    pub(crate) top: AtomicBool,
    /// What the disks read and write.
    pub(crate) disk: AtomicBool,
    /// What the network carries.
    pub(crate) network: AtomicBool,
    /// The panel shows: the battery too, and a sample a second.
    pub(crate) live: AtomicBool,
}

/// What one process had used at the last sample.
struct Seen {
    /// When it started (mach time): a new process under a reused id differs.
    start: u64,
    /// Processor time, in nanoseconds.
    cpu: u64,
    app: Option<String>,
    /// The app's bundle, for its icon.
    bundle: Option<String>,
}

/// Takes samples, each against the one before.
pub(crate) struct Probe {
    host: libc::mach_port_t,
    /// Mach time to nanoseconds.
    timebase: (u64, u64),
    cores: u64,
    page_size: u64,
    total: u64,
    /// What to read besides.
    asked: Arc<Asked>,
    ticks: Option<Ticks>,
    /// Each core's ticks at the last sample.
    per_core: Vec<Ticks>,
    /// How many efficiency cores the Mac has (0: one kind of core).
    efficiency: usize,
    at: Option<Instant>,
    seen: HashMap<i32, Seen>,
    /// The disks' byte counts at the last sample.
    disk: Option<(Instant, u64, u64)>,
    /// The network's counters at the last sample.
    network: Option<(Instant, Vec<network::read::Counter>)>,
    battery: battery::probe::Probe,
}

impl Probe {
    pub(crate) fn new(asked: Arc<Asked>) -> Self {
        let mut timebase = Timebase::default();
        // SAFETY: `timebase` is a valid, writable struct of the right layout.
        let ok = unsafe { mach_timebase_info(&mut timebase) } == 0 && timebase.denom != 0;
        let timebase = if ok {
            (u64::from(timebase.numer), u64::from(timebase.denom))
        } else {
            (1, 1)
        };
        // SAFETY: a plain query of this process's page size.
        let page_size = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
        Self {
            // SAFETY: returns a send right to this host; asked once.
            host: unsafe { mach_host_self() },
            timebase,
            cores: std::thread::available_parallelism().map_or(1, |n| n.get() as u64),
            page_size: u64::try_from(page_size).unwrap_or(4096),
            total: sysctl::<u64>("hw.memsize").unwrap_or(0),
            asked,
            ticks: None,
            per_core: Vec::new(),
            efficiency: efficiency_cores(),
            at: None,
            seen: HashMap::new(),
            disk: None,
            network: None,
            battery: battery::probe::Probe::default(),
        }
    }

    /// A sample against the last one; `None` the first time (there is
    /// nothing to compare with yet).
    pub(crate) fn sample(&mut self) -> Option<Sample> {
        let now = Instant::now();
        let ticks = self.ticks();
        let cpu = match (self.ticks, ticks) {
            (Some(before), Some(after)) => read::cpu_busy(before, after),
            _ => None,
        };
        self.ticks = ticks;
        let elapsed = self.at.map(|at| now.duration_since(at));
        self.at = Some(now);
        let top = if self.asked.top.load(Ordering::Relaxed) {
            let used = self.processes();
            let capacity = elapsed.map_or(0, |e| e.as_nanos() as u64 * self.cores);
            let mut top = read::top_apps(&used, capacity, TOP);
            for app in &mut top {
                app.bundle = self
                    .seen
                    .values()
                    .find(|seen| seen.app.as_deref() == Some(&app.name))
                    .and_then(|seen| seen.bundle.clone());
            }
            top
        } else {
            self.seen.clear();
            Vec::new()
        };
        let each = self.each_core();
        let cores = read::cores(&self.per_core, &each, self.efficiency);
        self.per_core = each;
        let disk = if self.asked.disk.load(Ordering::Relaxed) {
            self.disk(now)
        } else {
            self.disk = None;
            None
        };
        let network = if self.asked.network.load(Ordering::Relaxed) {
            self.network(now)
        } else {
            self.network = None;
            None
        };
        // Read at every pace (one cheap question to the power daemon): the
        // panel opens with its battery gauge already there, never growing
        // a block just after it opened.
        let battery = self.battery();
        elapsed?;
        Some(Sample {
            cpu,
            memory: self.memory(),
            thermal: thermal(),
            top,
            cores,
            disk,
            network,
            battery,
        })
    }

    /// Every core's ticks, in macOS's order (the efficiency cores first).
    fn each_core(&self) -> Vec<Ticks> {
        let mut count: libc::natural_t = 0;
        let mut info: *mut libc::c_int = std::ptr::null_mut();
        let mut info_count: libc::mach_msg_type_number_t = 0;
        // SAFETY: every out pointer is ours to fill; the kernel hands over
        // an array it allocated, freed below.
        let status = unsafe {
            host_processor_info(self.host, CPU_LOAD, &mut count, &mut info, &mut info_count)
        };
        if status != libc::KERN_SUCCESS || info.is_null() {
            return Vec::new();
        }
        let len = info_count as usize;
        // SAFETY: the kernel filled `info_count` integers at `info`.
        let all = unsafe { std::slice::from_raw_parts(info.cast_const(), len) };
        let ticks = all
            .as_chunks::<CPU_STATES>()
            .0
            .iter()
            .take(count as usize)
            .map(|core| Ticks(core.map(|ticks| ticks as u32)))
            .collect();
        // SAFETY: the array the call above allocated in this task, freed once.
        unsafe {
            libc::vm_deallocate(
                mach_task_self_,
                info as libc::vm_address_t,
                len * size_of::<libc::c_int>(),
            );
        }
        ticks
    }

    /// The disks' bytes read and written a second since the last sample.
    fn disk(&mut self, now: Instant) -> Option<Flow> {
        let (read_now, written_now) = disk_bytes()?;
        let flow = self.disk.map(|(then, read, written)| {
            let secs = now.duration_since(then).as_secs_f64();
            Flow {
                one: read::per_second(read, read_now, secs),
                other: read::per_second(written, written_now, secs),
            }
        });
        self.disk = Some((now, read_now, written_now));
        flow
    }

    /// What came down and went up a second since the last sample.
    fn network(&mut self, now: Instant) -> Option<Flow> {
        let (counters, _) = network::probe::interfaces();
        let flow = self.network.as_ref().and_then(|(then, before)| {
            let secs = now.duration_since(*then).as_secs_f64();
            network::read::rates(before, &counters, secs).map(|rates| Flow {
                one: rates.down,
                other: rates.up,
            })
        });
        self.network = Some((now, counters));
        flow
    }

    /// The battery, on a Mac that has one.
    fn battery(&mut self) -> Option<Power> {
        let battery = self.battery.read().flatten()?;
        let level = battery.level;
        Some(Power {
            percent: level.percent.min(100),
            charging: level.charging,
            plugged: level.plugged,
        })
    }

    fn ticks(&self) -> Option<Ticks> {
        let mut info = [0u32; 4];
        let mut count = libc::HOST_CPU_LOAD_INFO_COUNT;
        // SAFETY: `info` holds `count` integers, the size of
        // `host_cpu_load_info`.
        let status = unsafe {
            libc::host_statistics(
                self.host,
                libc::HOST_CPU_LOAD_INFO,
                info.as_mut_ptr().cast(),
                &mut count,
            )
        };
        (status == libc::KERN_SUCCESS).then_some(Ticks(info))
    }

    fn memory(&self) -> Option<Memory> {
        let mut vm = MaybeUninit::<libc::vm_statistics64>::zeroed();
        let mut count = libc::HOST_VM_INFO64_COUNT;
        // SAFETY: `vm` is `count` integers long, zeroed, and the kernel fills
        // at most that many.
        let status = unsafe {
            libc::host_statistics64(
                self.host,
                libc::HOST_VM_INFO64,
                vm.as_mut_ptr().cast(),
                &mut count,
            )
        };
        if status != libc::KERN_SUCCESS || self.total == 0 {
            return None;
        }
        // SAFETY: zeroed, then filled by the kernel: every field is an integer.
        let vm = unsafe { vm.assume_init() };
        let pages = Pages {
            internal: u64::from(vm.internal_page_count),
            purgeable: u64::from(vm.purgeable_count),
            wired: u64::from(vm.wire_count),
            compressed: u64::from(vm.compressor_page_count),
        };
        Some(Memory {
            used: read::memory_used(pages, self.page_size).min(self.total),
            total: self.total,
            pressure: sysctl::<i32>("kern.memorystatus_vm_pressure_level").and_then(read::pressure),
        })
    }

    /// Each readable process's app, with the processor time it used since
    /// the last sample; remembers what each had used.
    fn processes(&mut self) -> Vec<(String, u64)> {
        let mut used = Vec::new();
        let mut seen = HashMap::with_capacity(self.seen.len());
        for pid in pids() {
            let Some((start, cpu)) = self.cpu_time(pid) else {
                continue;
            };
            let before = self.seen.remove(&pid).filter(|s| s.start == start);
            let (delta, app, bundle) = match before {
                Some(before) => (cpu.saturating_sub(before.cpu), before.app, before.bundle),
                None => {
                    let chain = lineage(pid);
                    (0, read::owner_name(&chain), read::owner_bundle(&chain))
                }
            };
            if let Some(app) = &app
                && delta > 0
            {
                used.push((app.clone(), delta));
            }
            seen.insert(
                pid,
                Seen {
                    start,
                    cpu,
                    app,
                    bundle,
                },
            );
        }
        self.seen = seen;
        used
    }

    /// When `pid` started and the processor time it used, in nanoseconds;
    /// `None` for another user's process.
    fn cpu_time(&self, pid: i32) -> Option<(u64, u64)> {
        let mut info = MaybeUninit::<libc::rusage_info_v2>::zeroed();
        // SAFETY: `info` is a `rusage_info_v2`, the flavour asked for.
        let status =
            unsafe { libc::proc_pid_rusage(pid, libc::RUSAGE_INFO_V2, info.as_mut_ptr().cast()) };
        if status != 0 {
            return None;
        }
        // SAFETY: filled by the call; every field is an integer.
        let info = unsafe { info.assume_init() };
        let ticks = info.ri_user_time.saturating_add(info.ri_system_time);
        let (numer, denom) = self.timebase;
        let ns = (u128::from(ticks) * u128::from(numer) / u128::from(denom)) as u64;
        Some((info.ri_proc_start_abstime, ns))
    }
}

/// Every process id on the Mac.
fn pids() -> Vec<i32> {
    // SAFETY: a null buffer asks for the count only.
    let count = unsafe { libc::proc_listallpids(std::ptr::null_mut(), 0) };
    let Ok(count) = usize::try_from(count) else {
        return Vec::new();
    };
    let mut pids = vec![0i32; count + 32];
    let bytes = (pids.len() * size_of::<i32>()) as libc::c_int;
    // SAFETY: `pids` holds `bytes` bytes.
    let got = unsafe { libc::proc_listallpids(pids.as_mut_ptr().cast(), bytes) };
    pids.truncate(usize::try_from(got).unwrap_or(0).min(pids.len()));
    pids.retain(|&pid| pid > 0);
    pids
}

/// The executable's path of `pid`.
fn path(pid: i32) -> Option<String> {
    let mut buffer = vec![0u8; PATH_MAX];
    // SAFETY: `buffer` holds `PATH_MAX` bytes.
    let len = unsafe { libc::proc_pidpath(pid, buffer.as_mut_ptr().cast(), PATH_MAX as u32) };
    let len = usize::try_from(len).ok().filter(|&len| len > 0)?;
    buffer.truncate(len.min(PATH_MAX));
    String::from_utf8(buffer).ok()
}

/// How many parents are looked at for the app a process was started from.
const LINEAGE: usize = 8;

/// The executable paths of `pid` and of its parents, nearest first, up to
/// (not counting) `launchd`.
fn lineage(pid: i32) -> Vec<String> {
    let mut chain = Vec::new();
    let mut pid = pid;
    while pid > 1 && chain.len() < LINEAGE {
        let Some(path) = path(pid) else {
            break;
        };
        chain.push(path);
        match parent(pid) {
            Some(parent) if parent != pid => pid = parent,
            _ => break,
        }
    }
    chain
}

/// The parent of `pid`.
fn parent(pid: i32) -> Option<i32> {
    let mut info = MaybeUninit::<libc::proc_bsdinfo>::zeroed();
    let size = size_of::<libc::proc_bsdinfo>() as libc::c_int;
    // SAFETY: `info` is a `proc_bsdinfo`, `size` bytes, the flavour asked for.
    let got = unsafe {
        libc::proc_pidinfo(
            pid,
            libc::PROC_PIDTBSDINFO,
            0,
            info.as_mut_ptr().cast(),
            size,
        )
    };
    if got != size {
        return None;
    }
    // SAFETY: filled by the call; every field is plain data.
    let info = unsafe { info.assume_init() };
    i32::try_from(info.pbi_ppid).ok()
}

/// How many efficiency cores the Mac has: the second performance level's
/// cores on Apple silicon, none on a Mac with one kind.
fn efficiency_cores() -> usize {
    let levels = sysctl::<i32>("hw.nperflevels").unwrap_or(1);
    if levels < 2 {
        return 0;
    }
    sysctl::<i32>("hw.perflevel1.logicalcpu")
        .and_then(|n| usize::try_from(n).ok())
        .unwrap_or(0)
}

/// What every disk read and wrote since the Mac started, in bytes: the
/// `Statistics` of each `IOBlockStorageDriver`.
fn disk_bytes() -> Option<(u64, u64)> {
    // SAFETY: a NUL-terminated class name; the dictionary is consumed by
    // the next call.
    let matching = unsafe { IOServiceMatching(c"IOBlockStorageDriver".as_ptr()) };
    if matching.is_null() {
        return None;
    }
    let mut found = 0u32;
    // SAFETY: port 0 is the default main port; `matching` is consumed and
    // `found` is ours to fill.
    if unsafe { IOServiceGetMatchingServices(0, matching, &mut found) } != 0 || found == 0 {
        return None;
    }
    let key = CFString::from_str("Statistics");
    let key_ptr: *const CFString = &*key;
    let read_key = CFString::from_str("Bytes (Read)");
    let write_key = CFString::from_str("Bytes (Write)");
    let (mut read, mut written, mut any) = (0u64, 0u64, false);
    loop {
        // SAFETY: `found` is a live iterator; each entry is released below.
        let entry = unsafe { IOIteratorNext(found) };
        if entry == 0 {
            break;
        }
        // SAFETY: `entry` is a live registry entry, `key` a CFString; the
        // value comes retained and `owned` takes it.
        let stats = owned(unsafe {
            IORegistryEntryCreateCFProperty(entry, key_ptr.cast(), std::ptr::null(), 0)
        });
        if let Some(dict) = stats
            .as_deref()
            .and_then(|s| s.downcast_ref::<CFDictionary>())
        {
            // SAFETY: the statistics dictionary holds CF strings and numbers.
            let dict = unsafe { dict.cast_unchecked::<CFString, CFType>() };
            let number = |name: &CFString| {
                dict.get(name)
                    .and_then(|v| v.downcast_ref::<CFNumber>().and_then(CFNumber::as_i64))
                    .and_then(|n| u64::try_from(n).ok())
            };
            if let Some(n) = number(&read_key) {
                read = read.saturating_add(n);
                any = true;
            }
            if let Some(n) = number(&write_key) {
                written = written.saturating_add(n);
                any = true;
            }
        }
        // SAFETY: releases the entry the iterator gave.
        unsafe { IOObjectRelease(entry) };
    }
    // SAFETY: releases the iterator this function got.
    unsafe { IOObjectRelease(found) };
    any.then_some((read, written))
}

/// A retained CF object from a "Copy" or "Create" call, released when dropped.
fn owned(ptr: *const c_void) -> Option<CFRetained<CFType>> {
    let ptr = NonNull::new(ptr.cast_mut())?.cast::<CFType>();
    // SAFETY: the caller got `ptr` from a call that hands over a reference.
    Some(unsafe { CFRetained::from_raw(ptr) })
}

/// The Mac's warmth. Its own autorelease pool: the watcher's thread has none.
fn thermal() -> Option<Thermal> {
    autoreleasepool(|_| {
        let state = NSProcessInfo::processInfo().thermalState();
        read::thermal(state.0)
    })
}

/// A number-valued `sysctl` by name.
fn sysctl<T: Copy + Default>(name: &str) -> Option<T> {
    let name = CString::new(name).ok()?;
    let mut value = T::default();
    let mut size = size_of::<T>();
    // SAFETY: `value` is `size` bytes, and nothing is written.
    let status = unsafe {
        libc::sysctlbyname(
            name.as_ptr(),
            (&raw mut value).cast::<c_void>(),
            &mut size,
            std::ptr::null_mut(),
            0,
        )
    };
    (status == 0 && size == size_of::<T>()).then_some(value)
}
