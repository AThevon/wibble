//! Where the app runs from, and how it moves itself to Applications.
//!
//! An app opened straight from its disk image, or one macOS runs from a
//! random read-only copy (App Translocation: a downloaded app opened
//! before it was moved), cannot be updated in place and is not where
//! macOS looks for an app to open at login. [`Seat`] says which of these
//! it is, from the path of the executable alone ([`seat_of`], pure);
//! [`move_to`] copies the bundle into an Applications folder, swapping it
//! in whole, and [`relaunch`] opens that copy once this one has quit.
//! Before the move, the other copies of the app still running are asked
//! to quit (`app::relocate`), and [`wait_for_end`] gives them a moment.
//!
//! A build from the checkout (`cargo run`, a test, an example) is no
//! bundle: it is [`Seat::Loose`], and nothing here ever moves it.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Where the running app is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Seat {
    /// No app bundle around the executable: a build from the checkout.
    Loose,
    /// In `/Applications` or `~/Applications` (a folder under them too).
    Installed,
    /// On a mounted disk image: a read-only volume under `/Volumes`.
    DiskImage,
    /// Run by macOS from a random read-only copy (App Translocation).
    Translocated,
    /// A bundle anywhere else (the Desktop, a build folder).
    Elsewhere,
}

impl Seat {
    /// Whether the app should be moved before it is used for good: it
    /// cannot update itself there, nor open at login.
    pub fn is_temporary(self) -> bool {
        matches!(self, Seat::DiskImage | Seat::Translocated)
    }
}

/// The folder macOS runs translocated apps from, somewhere in its path.
const TRANSLOCATION: &str = "AppTranslocation";
/// Where volumes are mounted.
const VOLUMES: &str = "/Volumes";
/// The Applications folder of every user.
pub const APPLICATIONS: &str = "/Applications";

/// The bundle (`Wibble.app`) around the executable `exe`
/// (`Wibble.app/Contents/MacOS/wibble`), if it is in one.
pub fn bundle_of(exe: &Path) -> Option<PathBuf> {
    let macos = exe.parent()?;
    let contents = macos.parent()?;
    let bundle = contents.parent()?;
    let named = |path: &Path, name: &str| path.file_name().is_some_and(|n| n == name);
    let is_app = bundle.extension().is_some_and(|ext| ext == "app");
    (named(macos, "MacOS") && named(contents, "Contents") && is_app).then(|| bundle.to_path_buf())
}

/// The Applications folder of the user whose home is `home`.
pub fn user_applications(home: &Path) -> PathBuf {
    home.join("Applications")
}

/// Where `bundle` is: `home` the user's home, `read_only` whether the
/// volume it is on cannot be written.
pub fn seat_of(bundle: Option<&Path>, home: Option<&Path>, read_only: bool) -> Seat {
    let Some(bundle) = bundle else {
        return Seat::Loose;
    };
    if bundle
        .components()
        .any(|part| part.as_os_str() == TRANSLOCATION)
    {
        return Seat::Translocated;
    }
    if bundle.starts_with(VOLUMES) && read_only {
        return Seat::DiskImage;
    }
    let mine = home.map(user_applications);
    if bundle.starts_with(APPLICATIONS) || mine.is_some_and(|mine| bundle.starts_with(mine)) {
        return Seat::Installed;
    }
    Seat::Elsewhere
}

/// The folder the app moves to: everyone's Applications when this user
/// may write there, else the user's own (made if it is missing).
pub fn destination(system_writable: bool, home: Option<&Path>) -> Option<PathBuf> {
    if system_writable {
        return Some(PathBuf::from(APPLICATIONS));
    }
    home.map(user_applications)
}

/// What this launch found, read once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Running {
    pub seat: Seat,
    /// The bundle, when there is one.
    pub bundle: Option<PathBuf>,
    /// Where its disk image is mounted: the volume the app runs from, or
    /// the one a translocated copy was made from (a downloaded image is
    /// in quarantine, so macOS runs the app on it from such a copy).
    pub volume: Option<PathBuf>,
}

/// The disk image an app is run from: `mount` the volume its bundle is
/// on (where it is mounted, what is mounted there), `image_at` whether a
/// path is on a read-only volume under `/Volumes` and where that one is
/// mounted. On the image itself, its mount point; for a translocated
/// copy, the mount point of what macOS made the copy from (the copy is a
/// mount of the app's own folder), when that is on an image.
pub fn image_of(
    seat: Seat,
    mount: Option<(&Path, &Path)>,
    image_at: &dyn Fn(&Path) -> Option<PathBuf>,
) -> Option<PathBuf> {
    let (at, from) = mount?;
    match seat {
        Seat::DiskImage => Some(at.to_path_buf()),
        Seat::Translocated => image_at(from),
        _ => None,
    }
}

/// Where the read-only volume under `/Volumes` holding `path` is
/// mounted, if `path` is on one.
fn image_at(path: &Path) -> Option<PathBuf> {
    if !path.starts_with(VOLUMES) {
        return None;
    }
    let mount = mount_of(path)?;
    (mount.read_only && mount.at.starts_with(VOLUMES)).then_some(mount.at)
}

/// Where this app runs from, read once per launch.
pub fn running() -> &'static Running {
    static RUNNING: std::sync::OnceLock<Running> = std::sync::OnceLock::new();
    RUNNING.get_or_init(|| {
        let bundle = std::env::current_exe().ok().and_then(|exe| bundle_of(&exe));
        let mount = bundle.as_deref().and_then(mount_of);
        let home = std::env::var_os("HOME").map(PathBuf::from);
        let seat = seat_of(
            bundle.as_deref(),
            home.as_deref(),
            mount.as_ref().is_some_and(|mount| mount.read_only),
        );
        let volume = image_of(
            seat,
            mount
                .as_ref()
                .map(|mount| (mount.at.as_path(), mount.from.as_path())),
            &image_at,
        );
        Running {
            seat,
            volume,
            bundle,
        }
    })
}

/// The seat of this launch.
pub fn seat() -> Seat {
    running().seat
}

/// The volume a path is on.
struct Mount {
    at: PathBuf,
    /// What is mounted there: a device, or for a translocated copy the
    /// folder macOS mounted it from.
    from: PathBuf,
    read_only: bool,
}

/// The volume `path` is on, as `statfs` says.
fn mount_of(path: &Path) -> Option<Mount> {
    use std::os::unix::ffi::OsStrExt;
    let c_path = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
    // SAFETY: `statfs` fills the zeroed struct it is given from a valid C
    // string, and the struct is read only when it says it did.
    let stats = unsafe {
        let mut stats: libc::statfs = std::mem::zeroed();
        if libc::statfs(c_path.as_ptr(), &mut stats) != 0 {
            return None;
        }
        stats
    };
    // SAFETY: the kernel ends the mount point with a NUL within the array.
    let at = unsafe { std::ffi::CStr::from_ptr(stats.f_mntonname.as_ptr()) };
    // SAFETY: as the mount point.
    let from = unsafe { std::ffi::CStr::from_ptr(stats.f_mntfromname.as_ptr()) };
    Some(Mount {
        at: PathBuf::from(std::ffi::OsStr::from_bytes(at.to_bytes())),
        from: PathBuf::from(std::ffi::OsStr::from_bytes(from.to_bytes())),
        read_only: stats.f_flags & (libc::MNT_RDONLY as u32) != 0,
    })
}

/// Whether this user may add an app to `folder`.
pub fn writable(folder: &Path) -> bool {
    use std::os::unix::ffi::OsStrExt;
    let Ok(c_path) = std::ffi::CString::new(folder.as_os_str().as_bytes()) else {
        return false;
    };
    // SAFETY: `access` only reads the C string.
    unsafe { libc::access(c_path.as_ptr(), libc::W_OK) == 0 }
}

/// Why a move did not happen.
#[derive(Debug)]
pub enum MoveError {
    /// The folder could not be made or written.
    Folder(io::Error),
    /// The copy failed; nothing was changed.
    Copy(io::Error),
    /// The copy was made but could not take its place; the app that was
    /// there is back.
    Swap(io::Error),
}

impl std::fmt::Display for MoveError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MoveError::Folder(why) => write!(out, "the folder cannot be written: {why}"),
            MoveError::Copy(why) => write!(out, "the copy failed: {why}"),
            MoveError::Swap(why) => write!(out, "the copy could not take its place: {why}"),
        }
    }
}

/// Copies `bundle` into `folder` under its own name, with `copy` (which
/// copies a bundle whole, its signature and attributes included), and
/// gives the path of the copy. The copy is made beside its place first
/// and swapped in by a rename: an app already there under that name
/// stays whole until the new one is ready, comes back if the swap fails,
/// and is removed once it succeeded.
pub fn move_to(
    bundle: &Path,
    folder: &Path,
    copy: &dyn Fn(&Path, &Path) -> io::Result<()>,
) -> Result<PathBuf, MoveError> {
    let name = bundle
        .file_name()
        .ok_or_else(|| MoveError::Copy(io::Error::other("the app has no name")))?;
    fs::create_dir_all(folder).map_err(MoveError::Folder)?;
    let target = folder.join(name);
    let sibling = |tag: &str| {
        let mut hidden = std::ffi::OsString::from(".");
        hidden.push(name);
        hidden.push(tag);
        folder.join(hidden)
    };
    let (coming, leaving) = (sibling(".coming"), sibling(".leaving"));
    // What an earlier try may have left.
    for stale in [&coming, &leaving] {
        let _ = fs::remove_dir_all(stale);
    }
    if let Err(why) = copy(bundle, &coming) {
        let _ = fs::remove_dir_all(&coming);
        return Err(MoveError::Copy(why));
    }
    let was_there = target.exists();
    if was_there && let Err(why) = fs::rename(&target, &leaving) {
        let _ = fs::remove_dir_all(&coming);
        return Err(MoveError::Swap(why));
    }
    if let Err(why) = fs::rename(&coming, &target) {
        if was_there {
            let _ = fs::rename(&leaving, &target);
        }
        let _ = fs::remove_dir_all(&coming);
        return Err(MoveError::Swap(why));
    }
    let _ = fs::remove_dir_all(&leaving);
    Ok(target)
}

/// Copies the bundle `from` to `to` with macOS's `ditto` (resource forks,
/// extended attributes and the signature kept), then takes the download's
/// quarantine off the copy: the user already opened this app, and a copy
/// still in quarantine would be translocated again.
pub fn ditto(from: &Path, to: &Path) -> io::Result<()> {
    let status = Command::new("/usr/bin/ditto")
        .arg(from)
        .arg(to)
        .stdin(Stdio::null())
        .status()?;
    if !status.success() {
        return Err(io::Error::other(format!("ditto ended with {status}")));
    }
    // Best effort: without it the copy still opens, translocated.
    let _ = Command::new("/usr/bin/xattr")
        .args(["-d", "-r", "com.apple.quarantine"])
        .arg(to)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .status();
    Ok(())
}

/// How long the move waits for the other copies of the app to quit.
pub const OTHERS_QUIT_WAIT: Duration = Duration::from_secs(3);

/// Waits until none of `pids` is `alive` any more, or `wait` has passed,
/// looking every tenth of a second. True when they all ended in time.
pub fn wait_for_end(
    pids: &[libc::pid_t],
    wait: Duration,
    alive: &dyn Fn(libc::pid_t) -> bool,
) -> bool {
    let until = Instant::now() + wait;
    loop {
        if !pids.iter().any(|&pid| alive(pid)) {
            return true;
        }
        if Instant::now() >= until {
            return false;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Whether the process `pid` still runs.
pub fn alive(pid: libc::pid_t) -> bool {
    // SAFETY: signal 0 sends nothing, it only asks whether `pid` exists.
    unsafe { libc::kill(pid, 0) == 0 }
}

/// The shell lines that wait for this process to end, open the app, then
/// eject the disk image it came from, if any. The paths are handed as
/// arguments (`$1`: the pid, `$2`: the app, `$3`: the volume), never
/// written into the script.
const RELAUNCH: &str = "while /bin/kill -0 \"$1\" 2>/dev/null; do /bin/sleep 0.2; done; \
/usr/bin/open \"$2\"; \
if [ -n \"$3\" ]; then /usr/bin/hdiutil detach \"$3\" -quiet; fi";

/// Opens `app` once this process has ended, then ejects `volume` (the
/// disk image it ran from). The caller quits right after.
pub fn relaunch(app: &Path, volume: Option<&Path>) -> io::Result<()> {
    Command::new("/bin/sh")
        .arg("-c")
        .arg(RELAUNCH)
        .arg("wibble-relaunch")
        .arg(std::process::id().to_string())
        .arg(app)
        .arg(volume.map(Path::as_os_str).unwrap_or_default())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wait_ends_at_once_when_no_other_copy_runs() {
        let started = Instant::now();
        assert!(wait_for_end(&[], Duration::from_secs(3), &|_| true));
        assert!(wait_for_end(&[41, 42], Duration::from_secs(3), &|_| false));
        assert!(started.elapsed() < Duration::from_secs(1));
    }

    #[test]
    fn the_wait_ends_when_the_other_copies_have_quit() {
        let looks = std::cell::Cell::new(0);
        let alive = |pid: libc::pid_t| {
            looks.set(looks.get() + 1);
            pid == 42 && looks.get() < 4
        };
        assert!(wait_for_end(&[41, 42], Duration::from_secs(3), &alive));
    }

    #[test]
    fn a_copy_that_will_not_quit_is_left_after_the_wait() {
        let started = Instant::now();
        assert!(!wait_for_end(&[42], Duration::from_millis(250), &|_| true));
        assert!(started.elapsed() >= Duration::from_millis(250));
    }

    #[test]
    fn this_process_is_alive() {
        assert!(alive(std::process::id() as libc::pid_t));
    }

    fn seat(bundle: &str, read_only: bool) -> Seat {
        seat_of(
            Some(Path::new(bundle)),
            Some(Path::new("/Users/me")),
            read_only,
        )
    }

    #[test]
    fn only_an_executable_in_a_bundle_has_one() {
        assert_eq!(
            bundle_of(Path::new("/Applications/Wibble.app/Contents/MacOS/wibble")),
            Some(PathBuf::from("/Applications/Wibble.app"))
        );
        assert_eq!(
            bundle_of(Path::new("/Users/me/wibble/target/debug/wibble")),
            None
        );
        assert_eq!(
            bundle_of(Path::new("/Users/me/target/debug/deps/wibble-0a1b")),
            None
        );
        // A folder that only looks like one.
        assert_eq!(
            bundle_of(Path::new("/x/Wibble/Contents/MacOS/wibble")),
            None
        );
        assert_eq!(bundle_of(Path::new("/x/Wibble.app/MacOS/wibble")), None);
        assert_eq!(bundle_of(Path::new("wibble")), None);
    }

    #[test]
    fn the_image_is_the_volume_it_runs_from_or_the_one_its_copy_was_made_from() {
        let on_image = |path: &Path| {
            path.starts_with("/Volumes/Wibble")
                .then(|| PathBuf::from("/Volumes/Wibble"))
        };
        // Straight from the image (one built here, not in quarantine).
        assert_eq!(
            image_of(
                Seat::DiskImage,
                Some((Path::new("/Volumes/Wibble"), Path::new("/dev/disk4s1"))),
                &on_image
            ),
            Some(PathBuf::from("/Volumes/Wibble"))
        );
        // A downloaded image: macOS runs the app from a copy of it.
        let copy = Path::new("/private/var/folders/x/T/AppTranslocation/0A1B");
        for from in ["/Volumes/Wibble/Wibble.app", "/Volumes/Wibble"] {
            assert_eq!(
                image_of(Seat::Translocated, Some((copy, Path::new(from))), &on_image),
                Some(PathBuf::from("/Volumes/Wibble")),
                "{from}"
            );
        }
        // A copy of an app in Downloads: no image to eject.
        assert_eq!(
            image_of(
                Seat::Translocated,
                Some((copy, Path::new("/Users/me/Downloads/Wibble.app"))),
                &on_image
            ),
            None
        );
        // Nowhere else, whatever the volume.
        for seat in [Seat::Installed, Seat::Elsewhere, Seat::Loose] {
            assert_eq!(
                image_of(
                    seat,
                    Some((Path::new("/Volumes/Wibble"), Path::new("/Volumes/Wibble"))),
                    &on_image
                ),
                None,
                "{seat:?}"
            );
        }
        assert_eq!(image_of(Seat::DiskImage, None, &on_image), None);
    }

    #[test]
    fn the_seat_follows_the_path() {
        assert_eq!(
            seat_of(None, Some(Path::new("/Users/me")), false),
            Seat::Loose
        );
        assert_eq!(seat("/Applications/Wibble.app", false), Seat::Installed);
        assert_eq!(
            seat("/Applications/Tools/Wibble.app", false),
            Seat::Installed
        );
        assert_eq!(
            seat("/Users/me/Applications/Wibble.app", false),
            Seat::Installed
        );
        assert_eq!(seat("/Volumes/Wibble/Wibble.app", true), Seat::DiskImage);
        // A drive one can write on is a place to keep an app.
        assert_eq!(seat("/Volumes/Work/Wibble.app", false), Seat::Elsewhere);
        assert_eq!(
            seat(
                "/private/var/folders/x1/abc/T/AppTranslocation/6F3A/d/Wibble.app",
                true
            ),
            Seat::Translocated
        );
        assert_eq!(
            seat("/Users/me/Downloads/Wibble.app", false),
            Seat::Elsewhere
        );
        assert_eq!(
            seat("/Users/you/Applications/Wibble.app", false),
            Seat::Elsewhere,
            "another user's folder is not this one's"
        );
        assert_eq!(
            seat("/ApplicationsOld/Wibble.app", false),
            Seat::Elsewhere,
            "whole path parts only"
        );
    }

    #[test]
    fn only_a_disk_image_or_a_translocated_copy_is_temporary() {
        for (seat, temporary) in [
            (Seat::Loose, false),
            (Seat::Installed, false),
            (Seat::Elsewhere, false),
            (Seat::DiskImage, true),
            (Seat::Translocated, true),
        ] {
            assert_eq!(seat.is_temporary(), temporary, "{seat:?}");
        }
    }

    #[test]
    fn it_moves_to_everyones_applications_when_it_may() {
        let home = Path::new("/Users/me");
        assert_eq!(
            destination(true, Some(home)),
            Some(PathBuf::from("/Applications"))
        );
        assert_eq!(
            destination(false, Some(home)),
            Some(PathBuf::from("/Users/me/Applications"))
        );
        assert_eq!(destination(false, None), None);
    }

    /// A made-up bundle holding one file that says `what`.
    fn bundle_in(folder: &Path, what: &str) -> PathBuf {
        let bundle = folder.join("Wibble.app");
        fs::create_dir_all(bundle.join("Contents/MacOS")).unwrap();
        fs::write(bundle.join("Contents/MacOS/wibble"), what).unwrap();
        bundle
    }

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("wibble-install-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Copies a folder whole, as `ditto` would.
    fn plain_copy(from: &Path, to: &Path) -> io::Result<()> {
        fs::create_dir_all(to)?;
        for entry in fs::read_dir(from)? {
            let entry = entry?;
            let target = to.join(entry.file_name());
            if entry.file_type()?.is_dir() {
                plain_copy(&entry.path(), &target)?;
            } else {
                fs::copy(entry.path(), target)?;
            }
        }
        Ok(())
    }

    fn says(app: &Path) -> String {
        fs::read_to_string(app.join("Contents/MacOS/wibble")).unwrap()
    }

    fn names(folder: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn the_copy_lands_under_its_name_in_a_folder_made_for_it() {
        let dir = scratch("fresh");
        let bundle = bundle_in(&dir.join("image"), "new");
        let apps = dir.join("home/Applications");
        let moved = move_to(&bundle, &apps, &plain_copy).unwrap();
        assert_eq!(moved, apps.join("Wibble.app"));
        assert_eq!(says(&moved), "new");
        assert_eq!(names(&apps), ["Wibble.app"], "nothing left beside it");
        assert_eq!(says(&bundle), "new", "the one it ran from is untouched");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn it_replaces_the_app_already_there() {
        let dir = scratch("replace");
        let bundle = bundle_in(&dir.join("image"), "new");
        let apps = dir.join("Applications");
        bundle_in(&apps, "old");
        let moved = move_to(&bundle, &apps, &plain_copy).unwrap();
        assert_eq!(says(&moved), "new");
        assert_eq!(names(&apps), ["Wibble.app"]);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_copy_that_fails_leaves_the_app_there_as_it_was() {
        let dir = scratch("fails");
        let bundle = bundle_in(&dir.join("image"), "new");
        let apps = dir.join("Applications");
        bundle_in(&apps, "old");
        let half = |from: &Path, to: &Path| {
            plain_copy(from, to)?;
            Err(io::Error::other("the disk is full"))
        };
        let why = move_to(&bundle, &apps, &half).unwrap_err();
        assert!(matches!(why, MoveError::Copy(_)), "{why}");
        assert_eq!(says(&apps.join("Wibble.app")), "old");
        assert_eq!(names(&apps), ["Wibble.app"], "the half copy is gone");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn what_an_earlier_try_left_is_cleared_first() {
        let dir = scratch("stale");
        let bundle = bundle_in(&dir.join("image"), "new");
        let apps = dir.join("Applications");
        fs::create_dir_all(apps.join(".Wibble.app.coming/junk")).unwrap();
        let moved = move_to(&bundle, &apps, &plain_copy).unwrap();
        assert_eq!(says(&moved), "new");
        assert_eq!(names(&apps), ["Wibble.app"]);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn the_relaunch_script_never_carries_a_path() {
        assert!(RELAUNCH.contains("\"$1\"") && RELAUNCH.contains("\"$2\""));
        assert!(RELAUNCH.contains("\"$3\""));
        assert!(!RELAUNCH.contains("Wibble"));
    }

    #[test]
    fn a_test_never_runs_from_a_bundle() {
        // What keeps every test and example away from the real login
        // item and from moving anything.
        assert_eq!(super::seat(), Seat::Loose);
        assert_eq!(running().bundle, None);
    }
}
