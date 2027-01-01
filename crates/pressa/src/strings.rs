//! Every word the window shows, in one place, so another language can be added later. Buttons, titles and menu
//! items use title-style capitalization, as Apple's guidelines ask; a button that opens a dialog ends with "…".

pub const APP_NAME: &str = "Pressa";

pub const MINIMIZE: &str = "Minimize";
pub const MAXIMIZE: &str = "Maximize";
pub const RESTORE: &str = "Restore";
pub const CLOSE_WINDOW: &str = "Close";

pub const FILES: &str = "Files";
pub const ADD_FILES: &str = "Add Files…";
pub const ADD_FOLDER: &str = "Add Folder…";
#[cfg(not(target_os = "macos"))]
pub const ADD_FILES_TIP: &str = "ZIP, CBZ, RAR, CBR or EPUB (Ctrl+O)";
#[cfg(target_os = "macos")]
pub const ADD_FILES_TIP: &str = "ZIP, CBZ, RAR, CBR or EPUB (\u{2318}O)";
#[cfg(not(target_os = "macos"))]
pub const ADD_FOLDER_TIP: &str =
    "Every comic archive in a folder and its subfolders (Ctrl+Shift+O)";
#[cfg(target_os = "macos")]
pub const ADD_FOLDER_TIP: &str =
    "Every comic archive in a folder and its subfolders (\u{21e7}\u{2318}O)";
pub const CLEAR_FINISHED: &str = "Clear Finished";
pub const REMOVE: &str = "Remove from the list";
pub const DISMISS: &str = "Dismiss";

pub const EMPTY_TITLE: &str = "Add Comics to Optimize";
pub const EMPTY_BODY: &str = "ZIP, CBZ, RAR, CBR and EPUB. Pressa writes a new, smaller file; the originals stay as they are.";
#[cfg(not(target_os = "macos"))]
pub const EMPTY_PASTE_DROP: &str =
    "You can also drop files here, or paste their paths with Ctrl+V.";
// The Finder copies a file's name, not its path, so on macOS pasting is not offered as a way in.
#[cfg(target_os = "macos")]
pub const EMPTY_PASTE_DROP: &str = "You can also drop files here.";
pub const DROP_HERE: &str = "Drop to Add";

pub const PICK_FILES: &str = "Choose Comic Archives";
pub const PICK_FOLDER: &str = "Choose a Folder of Comics";
pub const PICK_OUT_DIR: &str = "Choose Where to Save";
pub const ARCHIVES: &str = "Comic archives";

pub const SIZE: &str = "Page Size";
pub const SIZE_HELP: &str = "Pages are scaled down to fit inside this box, never up.";
pub const CUSTOM: &str = "Custom";
pub const ORIGINAL_SIZE: &str = "Original";
pub const NO_RESIZE: &str = "No resizing";
pub const WIDTH: &str = "Width";
pub const HEIGHT: &str = "Height";

pub const FORMAT: &str = "Image Format";
pub const KEEP: &str = "Keep";
pub const FORMAT_JPEG: &str = "Small files that open in every reader.";
pub const FORMAT_WEBP_LOSSY: &str =
    "Smaller than JPEG for the same look. Some older readers can't open WebP.";
pub const FORMAT_WEBP: &str = "Lossless: exact pages, larger files, slow to write.";
pub const WEBP_LOSSLESS: &str = "Lossless";
pub const FORMAT_AVIF: &str =
    "The smallest files; slower to write, and older readers can't open them.";
pub const FORMAT_PNG: &str = "Lossless and the largest files. For pages that must stay exact.";
pub const FORMAT_ORIGINAL: &str = "Each page keeps its own format.";
pub const ANIMATED_NOTE: &str = "Animated GIF and WebP pages always become animated WebP.";

pub const QUALITY: &str = "Quality";
pub const QUALITY_HELP: &str =
    "Higher keeps more detail and makes larger files. 85 is a good start.";
pub const QUALITY_OFF_WEBP: &str = "WebP pages are lossless, so there is no quality to set.";
pub const QUALITY_OFF_PNG: &str = "PNG pages are lossless, so there is no quality to set.";
pub const QUALITY_OFF_AVIF: &str = "AVIF pages use a fixed quality.";
pub const QUALITY_OFF_KEEP: &str = "With Original size and Keep, pages are copied as they are.";

pub const CUSTOMIZE: &str = "Customize";
pub const SAVE_TO: &str = "Save To";
pub const NEXT_TO_ORIGINALS: &str = "Next to the originals";
pub const ANOTHER_FOLDER: &str = "In this folder:";
pub const CHOOSE: &str = "Choose…";
pub const ENDING: &str = "File Name Ending";
pub const IF_EXISTS: &str = "If the File Exists";
pub const EXISTS_SKIP: &str = "Skip It";
pub const EXISTS_REPLACE: &str = "Replace It";
pub const EXISTS_KEEP_BOTH: &str = "Keep Both (Add a Number)";
pub const FILTER: &str = "Resize Filter";
pub const FILTER_CATMULL: &str = "Sharp (Catmull-Rom)";
pub const FILTER_BILINEAR: &str = "Smooth and Fast (Bilinear)";
pub const FILTER_LANCZOS: &str = "Most Detail, Slowest (Lanczos3)";
pub const THREADS: &str = "Processor Cores";
pub const ANIMATED: &str = "Animated Pages";
pub const ANIM_KEEP_SMALLER: &str = "Keep the original when it's smaller";
pub const ANIM_KEYFRAMES: &str = "Add regular keyframes (faster to skip through)";
pub const RESET: &str = "Reset to Defaults";
pub const LOOK: &str = "Appearance";
pub const LOOKS: [&str; 3] = ["System", "Light", "Dark"];
pub const TINT: &str = "Color";
pub const TINTS: [&str; 7] = [
    "Teal", "Blue", "Violet", "Magenta", "Red", "Green", "Graphite",
];

pub const OPTIMIZE: &str = "Optimize";
#[cfg(not(target_os = "macos"))]
pub const OPTIMIZE_TIP: &str = "Shrink every file not done yet (Ctrl+Enter)";
#[cfg(target_os = "macos")]
pub const OPTIMIZE_TIP: &str = "Shrink every file not done yet (\u{2318}Return)";
pub const STOP: &str = "Stop";
pub const STOP_TIP: &str = "Stop after the pages in progress. Finished files stay.";
pub const STOPPING: &str = "Stopping…";
pub const SETTINGS_LOCKED: &str = "The settings can be changed again when this run is over.";

// The question asked when Esc is pressed or the window is closed during a run. The safe answer comes first.
pub const KEEP_OPTIMIZING: &str = "Keep Optimizing";
pub const STOP_TITLE: &str = "Stop Optimizing?";
pub const STOP_BODY: &str =
    "Files already done stay. The others go back to the list, ready for the next run.";
pub const CLOSE_TITLE: &str = "Pressa Is Still Optimizing";
pub const CLOSE_BODY: &str = "If you close the window, Pressa stops after the pages in progress. Files already done stay; the others are left as they were.";
pub const STOP_AND_CLOSE: &str = "Stop and Close";

pub const WAITING: &str = "Waiting";
pub const SKIPPED: &str = "Skipped";
pub const SKIPPED_DETAIL: &str =
    "The optimized file is already there. To redo it, choose Replace It under Customize.";
pub const FAILED: &str = "Failed";
pub const STOPPED: &str = "Stopped";
pub const REPLACES_ORIGINAL: &str =
    "This would replace the original file. Add a file name ending or choose another folder.";

pub const BAD_ENDING: &str = "The file name ending can't contain / \\ : * ? \" < > |";
pub const BAD_CUSTOM: &str = "Enter a width and a height for the custom size.";
pub const NO_OUT_DIR: &str =
    "The folder to save to is missing. Choose another one under Customize.";
pub const WOULD_REPLACE: &str = "With no file name ending, Replace It would overwrite the originals. Add an ending or choose another folder.";

pub fn not_supported(n: usize) -> String {
    match n {
        1 => "1 file was left out: Pressa opens ZIP, CBZ, RAR, CBR and EPUB.".into(),
        n => format!("{n} files were left out: Pressa opens ZIP, CBZ, RAR, CBR and EPUB."),
    }
}

pub fn files_count(n: usize) -> String {
    if n == 1 {
        "1 file".into()
    } else {
        format!("{n} files")
    }
}

pub fn pages(done: usize, total: usize) -> String {
    format!("{done} of {total} pages")
}

pub fn threads_auto(n: usize) -> String {
    format!("Automatic ({n} of {} Cores)", crate::job::cores())
}

pub fn working(done: usize, total: usize) -> String {
    format!("Optimizing {} of {total}", (done + 1).min(total))
}

pub fn finished(files: usize, before: &str, after: &str, saved: i64) -> String {
    format!(
        "{} optimized: {before} → {after}, {}",
        files_count(files),
        if saved >= 0 {
            format!("{saved}% smaller")
        } else {
            format!("{}% larger", -saved)
        }
    )
}

pub fn ending_example(suffix: &str) -> String {
    format!("Volume 1.cbz becomes Volume 1{suffix}.cbz")
}

// The menu at the top of the screen on macOS.
pub const MENU_HIDE: &str = "Hide Pressa";
pub const MENU_HIDE_OTHERS: &str = "Hide Others";
pub const MENU_SHOW_ALL: &str = "Show All";
pub const MENU_QUIT: &str = "Quit Pressa";

/// The right-click menu of the text fields.
pub const EDIT_MENU: [&str; 3] = ["Cut", "Copy", "Paste"];

#[cfg(test)]
mod tests {
    #[test]
    fn a_run_that_grew_says_larger() {
        assert!(super::finished(2, "1 MB", "900 KB", 10).ends_with("10% smaller"));
        assert!(super::finished(2, "1 MB", "1.05 MB", -5).ends_with("5% larger"));
    }
}
