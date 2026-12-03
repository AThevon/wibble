//! The system calls behind a battery reading: IOKit's power sources for the
//! level, and the IORegistry's `AppleSmartBattery` for cycles and health.
//! Plain C calls, declared here: these few do not justify a crate. Neither
//! needs a permission. Called on the watcher's thread, never from `poll`.

use std::ffi::{c_char, c_void};
use std::ptr::NonNull;
use std::time::{Duration, Instant};

use objc2_core_foundation::{
    CFArray, CFBoolean, CFDictionary, CFNumber, CFRetained, CFString, CFType,
};

use super::read::{self, Battery, Props, Raw, Wear};

/// Cycles and health change slowly: read again this often.
const WEAR_EVERY: Duration = Duration::from_secs(10 * 60);
/// The `AppleSmartBattery` properties read.
const WEAR_KEYS: [&str; 5] = [
    "CycleCount",
    "DesignCapacity",
    "NominalChargeCapacity",
    "AppleRawMaxCapacity",
    "BatteryData",
];

type IoObject = u32;

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    /// A snapshot of the power sources (+1).
    fn IOPSCopyPowerSourcesInfo() -> *const c_void;
    /// The sources in a snapshot, a `CFArray` (+1).
    fn IOPSCopyPowerSourcesList(blob: *const c_void) -> *const c_void;
    /// One source's description, a `CFDictionary` owned by the snapshot.
    fn IOPSGetPowerSourceDescription(blob: *const c_void, source: *const c_void) -> *const c_void;
    /// A matching dictionary (+1), consumed by `IOServiceGetMatchingService`.
    fn IOServiceMatching(name: *const c_char) -> *mut c_void;
    fn IOServiceGetMatchingService(main_port: u32, matching: *mut c_void) -> IoObject;
    /// One property of a registry entry (+1).
    fn IORegistryEntryCreateCFProperty(
        entry: IoObject,
        key: *const c_void,
        allocator: *const c_void,
        options: u32,
    ) -> *const c_void;
    fn IOObjectRelease(object: IoObject) -> i32;
}

/// Reads the battery, the wear only now and then.
#[derive(Default)]
pub(crate) struct Probe {
    wear: Option<(Wear, Instant)>,
}

impl Probe {
    /// `Some(None)` on a Mac without a battery; `None` when macOS could
    /// not say.
    pub(crate) fn read(&mut self) -> Option<Option<Battery>> {
        let sources = power_sources()?;
        let Some(level) = read::level(&sources) else {
            return Some(None);
        };
        let fresh = self.wear.filter(|(_, at)| at.elapsed() < WEAR_EVERY);
        let wear = match fresh {
            Some((wear, _)) => wear,
            None => {
                let wear = smart_battery()
                    .map(|props| read::wear(&props))
                    .unwrap_or_default();
                self.wear = Some((wear, Instant::now()));
                wear
            }
        };
        Some(Some(Battery { level, wear }))
    }
}

/// Whether this Mac has a battery, asked once (no permission); `true`
/// when macOS could not say.
pub(crate) fn present() -> bool {
    power_sources().is_none_or(|sources| read::level(&sources).is_some())
}

/// Every power source's description.
fn power_sources() -> Option<Vec<Props>> {
    // SAFETY: no argument; the snapshot comes retained, and `owned` takes it.
    let blob = owned(unsafe { IOPSCopyPowerSourcesInfo() })?;
    let blob_ptr: *const CFType = &*blob;
    // SAFETY: `blob` is a snapshot from the call above; the list comes retained.
    let list = owned(unsafe { IOPSCopyPowerSourcesList(blob_ptr.cast()) })?;
    let list = list.downcast_ref::<CFArray>()?;
    // SAFETY: a power sources list holds CF objects.
    let list = unsafe { list.cast_unchecked::<CFType>() };
    let mut sources = Vec::new();
    for source in list.iter() {
        let source_ptr: *const CFType = &*source;
        // SAFETY: `source` is from this snapshot's list; the description is
        // owned by `blob`, which outlives its use here.
        let description =
            unsafe { IOPSGetPowerSourceDescription(blob_ptr.cast(), source_ptr.cast()) };
        // SAFETY: a description is a `CFDictionary` (or null), kept alive by `blob`.
        let Some(description) = (unsafe { description.cast::<CFType>().as_ref() }) else {
            continue;
        };
        if let Some(dict) = description.downcast_ref::<CFDictionary>() {
            sources.push(props(dict, 0));
        }
    }
    Some(sources)
}

/// The few `AppleSmartBattery` properties the wear needs; `None` without one.
fn smart_battery() -> Option<Props> {
    // SAFETY: a NUL-terminated class name; the dictionary it returns is
    // consumed by the next call, so it is not released here.
    let matching = unsafe { IOServiceMatching(c"AppleSmartBattery".as_ptr()) };
    if matching.is_null() {
        return None;
    }
    // SAFETY: port 0 is the default main port; `matching` is consumed.
    let service = unsafe { IOServiceGetMatchingService(0, matching) };
    if service == 0 {
        return None;
    }
    let mut found = Props::new();
    for key in WEAR_KEYS {
        let name = CFString::from_str(key);
        let name_ptr: *const CFString = &*name;
        // SAFETY: `service` is a live registry entry, `name` a CFString;
        // the value comes retained and `owned` takes it.
        let value = owned(unsafe {
            IORegistryEntryCreateCFProperty(service, name_ptr.cast(), std::ptr::null(), 0)
        });
        if let Some(value) = value.as_deref().and_then(|v| raw(v, 1)) {
            found.insert(key.to_string(), value);
        }
    }
    // SAFETY: releases the entry this function got.
    unsafe { IOObjectRelease(service) };
    Some(found)
}

/// A retained CF object from a "Copy" or "Create" call, released when dropped.
fn owned(ptr: *const c_void) -> Option<CFRetained<CFType>> {
    let ptr = NonNull::new(ptr.cast_mut())?.cast::<CFType>();
    // SAFETY: the caller got `ptr` from a call that hands over a reference.
    Some(unsafe { CFRetained::from_raw(ptr) })
}

/// A dictionary's string keys and plain values, `depth` levels of nested
/// dictionaries deep.
fn props(dict: &CFDictionary, depth: u8) -> Props {
    // SAFETY: CF dictionaries hold CF objects.
    let dict = unsafe { dict.cast_unchecked::<CFType, CFType>() };
    let (keys, values) = dict.to_vecs();
    keys.iter()
        .zip(values.iter())
        .filter_map(|(key, value)| {
            let key = key.downcast_ref::<CFString>()?.to_string();
            Some((key, raw(value, depth)?))
        })
        .collect()
}

/// A CF value as a [`Raw`]; `None` for kinds the battery has no use for.
fn raw(value: &CFType, depth: u8) -> Option<Raw> {
    if let Some(flag) = value.downcast_ref::<CFBoolean>() {
        return Some(Raw::Bool(flag.as_bool()));
    }
    if let Some(number) = value.downcast_ref::<CFNumber>() {
        return number.as_i64().map(Raw::Int);
    }
    if let Some(text) = value.downcast_ref::<CFString>() {
        return Some(Raw::Text(text.to_string()));
    }
    match value.downcast_ref::<CFDictionary>() {
        Some(dict) if depth > 0 => Some(Raw::Dict(props(dict, depth - 1))),
        _ => None,
    }
}
