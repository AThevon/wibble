//! What the shelf asks of macOS: a bookmark to an original (which follows
//! a rename or a move, and resolves with no dialog and no disk mounted),
//! the Finder shown on files, files put on a pasteboard, a file of its own
//! put in the Trash, a small picture made of a picture.

use std::path::{Path, PathBuf};

use objc2::AllocAnyThread;
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::{Bool, ProtocolObject};
use objc2_app_kit::{
    NSBitmapImageFileType, NSBitmapImageRep, NSCompositingOperation, NSDeviceRGBColorSpace,
    NSGraphicsContext, NSImage, NSPasteboard, NSPasteboardWriting, NSWorkspace,
};
use objc2_foundation::{
    NSArray, NSDictionary, NSFileManager, NSMutableArray, NSPoint, NSRect, NSSize, NSString, NSURL,
    NSURLBookmarkCreationOptions, NSURLBookmarkResolutionOptions,
};

/// The longest side of a small picture, pixels.
const THUMB: f64 = 128.0;
/// A picture heavier than this is not opened for its small picture.
pub(crate) const THUMB_MAX_BYTES: u64 = 40 * 1024 * 1024;

fn url_of(path: &Path) -> Option<Retained<NSURL>> {
    Some(NSURL::fileURLWithPath(&NSString::from_str(path.to_str()?)))
}

/// A bookmark to the file at `path` (no security scope: the app is not
/// sandboxed), or `None` when macOS makes none.
pub(crate) fn bookmark(path: &Path) -> Option<Vec<u8>> {
    autoreleasepool(|_| {
        let url = url_of(path)?;
        let data = url
            .bookmarkDataWithOptions_includingResourceValuesForKeys_relativeToURL_error(
                NSURLBookmarkCreationOptions(0),
                None,
                None,
            )
            .ok()?;
        Some(data.to_vec())
    })
}

/// Where the file `bookmark` points at is now, and whether the bookmark
/// should be made again (the file moved). Never a dialog, never a disk
/// mounted; `None` when the file is gone.
pub(crate) fn resolve(bookmark: &[u8]) -> Option<(PathBuf, bool)> {
    autoreleasepool(|_| {
        let data = objc2_foundation::NSData::with_bytes(bookmark);
        let mut stale = Bool::NO;
        // SAFETY: `stale` outlives the call; no relative URL.
        let url = unsafe {
            NSURL::URLByResolvingBookmarkData_options_relativeToURL_bookmarkDataIsStale_error(
                &data,
                NSURLBookmarkResolutionOptions::WithoutUI
                    | NSURLBookmarkResolutionOptions::WithoutMounting,
                None,
                &mut stale,
            )
        }
        .ok()?;
        let path = PathBuf::from(url.path()?.to_string());
        Some((path, stale.as_bool()))
    })
}

/// Shows `paths` selected in the Finder.
pub(crate) fn reveal(paths: &[PathBuf]) {
    let urls: Vec<Retained<NSURL>> = paths.iter().filter_map(|path| url_of(path)).collect();
    if urls.is_empty() {
        return;
    }
    let urls = NSArray::from_retained_slice(&urls);
    NSWorkspace::sharedWorkspace().activateFileViewerSelectingURLs(&urls);
}

/// Puts `paths` on `board` as files (Cmd+V then pastes them in the Finder,
/// Mail, a chat); true when it took them.
pub(crate) fn copy_files(board: &NSPasteboard, paths: &[PathBuf]) -> bool {
    let writers = NSMutableArray::<ProtocolObject<dyn NSPasteboardWriting>>::new();
    for url in paths.iter().filter_map(|path| url_of(path)) {
        writers.addObject(ProtocolObject::from_ref(&*url));
    }
    if writers.is_empty() {
        return false;
    }
    board.clearContents();
    board.writeObjects(&writers)
}

/// The general pasteboard: where "Copy the files" puts them.
pub(crate) fn general_board() -> Retained<NSPasteboard> {
    NSPasteboard::generalPasteboard()
}

/// Puts the file at `path` in the Trash; true when it went.
pub(crate) fn trash(path: &Path) -> bool {
    autoreleasepool(|_| {
        let Some(url) = url_of(path) else {
            return false;
        };
        NSFileManager::defaultManager()
            .trashItemAtURL_resultingItemURL_error(&url, None)
            .is_ok()
    })
}

/// Makes a small PNG of the picture at `from` into `into`, its longest
/// side [`THUMB`] pixels at most; false when it is not a picture macOS
/// reads. Opens the file: only for a file the user just gave.
pub(crate) fn thumbnail(from: &Path, into: &Path) -> bool {
    autoreleasepool(|_| small_picture(from, into).is_some())
}

fn small_picture(from: &Path, into: &Path) -> Option<()> {
    let image =
        NSImage::initWithContentsOfFile(NSImage::alloc(), &NSString::from_str(from.to_str()?))?;
    let size = image.size();
    if size.width < 1.0 || size.height < 1.0 {
        return None;
    }
    let fit = (THUMB / size.width.max(size.height)).min(1.0);
    let (wide, high) = (
        (size.width * fit).round().max(1.0),
        (size.height * fit).round().max(1.0),
    );
    // SAFETY: no planes are given (AppKit makes them); 8 bits a sample,
    // RGBA, in the device's RGB.
    let rep = unsafe {
        NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(),
            std::ptr::null_mut(),
            wide as isize,
            high as isize,
            8,
            4,
            true,
            false,
            NSDeviceRGBColorSpace,
            0,
            0,
        )
    }?;
    let context = NSGraphicsContext::graphicsContextWithBitmapImageRep(&rep)?;
    NSGraphicsContext::saveGraphicsState_class();
    NSGraphicsContext::setCurrentContext(Some(&context));
    image.drawInRect_fromRect_operation_fraction(
        NSRect::new(NSPoint::ZERO, NSSize::new(wide, high)),
        NSRect::ZERO,
        NSCompositingOperation::Copy,
        1.0,
    );
    context.flushGraphics();
    NSGraphicsContext::restoreGraphicsState_class();
    // SAFETY: PNG takes no properties.
    let png = unsafe {
        rep.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new())
    }?;
    std::fs::write(into, png.to_vec()).ok()
}
