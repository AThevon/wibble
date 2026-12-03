//! Reads the startup disk's room: what the Finder calls available
//! (`NSURLVolumeAvailableCapacityForImportantUsageKey`, which counts what
//! macOS would clear to make room) and its whole size, with `statfs` when
//! Foundation does not answer. May take a moment: call it from the
//! watcher's thread, never from `poll`.

use std::ffi::CString;

use objc2::rc::autoreleasepool;
use objc2_foundation::{
    NSArray, NSNumber, NSString, NSURL, NSURLVolumeAvailableCapacityForImportantUsageKey,
    NSURLVolumeTotalCapacityKey,
};

use super::read::Space;

/// The startup disk.
const ROOT: &str = "/";

/// The startup disk's room, or `None` when macOS gives nothing.
pub(crate) fn read() -> Option<Space> {
    foundation().or_else(statfs)
}

fn foundation() -> Option<Space> {
    // Its own pool: the watcher's thread has none and never ends.
    autoreleasepool(|_| {
        // SAFETY: the keys are constant strings Foundation exports.
        let (free_key, total_key) = unsafe {
            (
                NSURLVolumeAvailableCapacityForImportantUsageKey,
                NSURLVolumeTotalCapacityKey,
            )
        };
        let url = NSURL::fileURLWithPath(&NSString::from_str(ROOT));
        let keys = NSArray::from_slice(&[free_key, total_key]);
        let values = url.resourceValuesForKeys_error(&keys).ok()?;
        let number = |key| {
            values
                .objectForKey(key)
                .and_then(|value| value.downcast::<NSNumber>().ok())
                .map(|n| n.longLongValue())
        };
        let free = u64::try_from(number(free_key)?).ok()?;
        let total = u64::try_from(number(total_key)?).ok()?;
        (total > 0).then_some(Space { free, total })
    })
}

/// What the file system says, without what macOS could clear.
fn statfs() -> Option<Space> {
    let path = CString::new(ROOT).ok()?;
    // SAFETY: a zeroed statfs is a valid out-parameter for the call.
    let mut stats: libc::statfs = unsafe { std::mem::zeroed() };
    // SAFETY: `path` is a valid C string and `stats` is ours to fill.
    if unsafe { libc::statfs(path.as_ptr(), &mut stats) } != 0 {
        return None;
    }
    let block = u64::from(stats.f_bsize);
    let total = stats.f_blocks.saturating_mul(block);
    let free = stats.f_bavail.saturating_mul(block);
    (total > 0).then_some(Space { free, total })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reads this Mac for real: `cargo test disk_reads_this_mac -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn disk_reads_this_mac() {
        let foundation = foundation().expect("Foundation answers");
        let statfs = statfs().expect("statfs answers");
        println!("Foundation: {foundation:?}\nstatfs: {statfs:?}");
        assert!(foundation.free <= foundation.total);
        assert!(
            foundation.free >= statfs.free,
            "what macOS could clear counts too"
        );
    }
}
