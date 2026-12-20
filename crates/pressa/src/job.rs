//! The list of files, the run on a worker thread, and the ways files get into the list.

use cbz_tools_optimizer_core::{
    OptimizeConfig, ProgressEvent, archive::is_supported_archive_path,
    processor::process_archives_gui,
};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc::Sender};

/// What reaches the window from other threads: the file dialogs and the run.
pub enum Msg {
    Add(Vec<PathBuf>),
    OutDir(PathBuf),
    Progress(ProgressEvent),
    /// The core returned: every file of the run is done, skipped, failed or stopped.
    Finished,
}

#[derive(Clone, Debug, PartialEq)]
pub enum State {
    Waiting,
    Working {
        done: usize,
        total: usize,
    },
    Done {
        before: u64,
        after: u64,
        output: PathBuf,
    },
    Skipped,
    Failed(String),
    Stopped,
}

impl State {
    pub fn finished(&self) -> bool {
        matches!(self, State::Done { .. } | State::Skipped)
    }
}

pub struct Item {
    pub path: PathBuf,
    /// The path as the core writes it in its events.
    pub key: String,
    pub bytes: u64,
    pub state: State,
}

impl Item {
    pub fn new(path: PathBuf) -> Item {
        let bytes = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        Item {
            key: path.display().to_string(),
            path,
            bytes,
            state: State::Waiting,
        }
    }
}

/// A run in progress: setting the flag asks the core to stop after the pages it is working on.
pub struct Run {
    pub cancel: Arc<AtomicBool>,
    pub keys: Vec<String>,
}

impl Run {
    pub fn stop(&self) {
        self.cancel.store(true, Ordering::Release);
    }

    pub fn stopping(&self) -> bool {
        self.cancel.load(Ordering::Acquire)
    }
}

/// Starts the core on its own thread; every event and the end come back through `tx`.
pub fn start(
    paths: Vec<PathBuf>,
    config: OptimizeConfig,
    tx: Sender<Msg>,
    ctx: eframe::egui::Context,
) -> Run {
    let cancel = Arc::new(AtomicBool::new(false));
    let keys = paths.iter().map(|p| p.display().to_string()).collect();
    let flag = Arc::clone(&cancel);
    std::thread::spawn(move || {
        process_archives_gui(&paths, &config, flag, |ev| {
            let _ = tx.send(Msg::Progress(ev));
            ctx.request_repaint();
        });
        let _ = tx.send(Msg::Finished);
        ctx.request_repaint();
    });
    Run { cancel, keys }
}

/// Updates the item an event is about. Returns false when no item has that path.
pub fn apply(items: &mut [Item], ev: ProgressEvent) -> bool {
    let key = match &ev {
        ProgressEvent::ZipStarted { path, .. }
        | ProgressEvent::ImageDone { zip_path: path, .. }
        | ProgressEvent::ZipDone { path, .. }
        | ProgressEvent::ZipSkipped { path, .. }
        | ProgressEvent::ZipError { path, .. } => path.clone(),
        ProgressEvent::AllDone { .. } => return true,
    };
    let Some(item) = items.iter_mut().find(|i| i.key == key) else {
        return false;
    };
    item.state = match ev {
        ProgressEvent::ZipStarted { image_count, .. } => State::Working {
            done: 0,
            total: image_count,
        },
        // Pages finish in any order, so they are counted rather than read from the index.
        ProgressEvent::ImageDone { total, .. } => match item.state {
            State::Working { done, .. } => State::Working {
                done: (done + 1).min(total),
                total,
            },
            _ => State::Working { done: 1, total },
        },
        ProgressEvent::ZipDone {
            input_bytes,
            output_bytes,
            output_path,
            ..
        } => State::Done {
            before: input_bytes,
            after: output_bytes,
            output: PathBuf::from(output_path),
        },
        ProgressEvent::ZipSkipped { .. } => State::Skipped,
        ProgressEvent::ZipError { message, .. } => State::Failed(message),
        ProgressEvent::AllDone { .. } => unreachable!(),
    };
    true
}

/// After the core returns: whatever of this run did not finish was stopped.
pub fn close_run(items: &mut [Item], run: &Run) {
    for item in items.iter_mut().filter(|i| run.keys.contains(&i.key)) {
        if matches!(item.state, State::Waiting | State::Working { .. }) {
            item.state = State::Stopped;
        }
    }
}

/// Adds what the core can open, once each, and returns how many paths were left out. A folder adds every archive
/// in it and in its subfolders, in name order, except the files an earlier run wrote there: their names end with
/// `suffix`. A file chosen on its own is added whatever its name.
pub fn add(items: &mut Vec<Item>, paths: Vec<PathBuf>, suffix: &str) -> usize {
    let mut found = Vec::new();
    let mut refused = 0;
    for p in paths {
        if p.is_dir() {
            collect(&p, &mut found, suffix);
        } else if p.is_file() && is_supported_archive_path(&p) {
            found.push(p);
        } else {
            refused += 1;
        }
    }
    for p in found {
        let item = Item::new(p);
        if !items.iter().any(|i| i.key == item.key) {
            items.push(item);
        }
    }
    refused
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>, suffix: &str) {
    let Ok(read) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<PathBuf> = read.flatten().map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        // Symbolic links to folders are not followed, so a loop of links cannot run forever.
        if p.is_dir() && !p.is_symlink() {
            collect(&p, out, suffix);
        } else if p.is_file() && is_supported_archive_path(&p) && !is_output(&p, suffix) {
            out.push(p);
        }
    }
}

/// Whether the name is one the core gives an output: `<name><suffix>.<ext>`, or `<name><suffix>(<n>).<ext>` when
/// Keep Both added a number.
fn is_output(path: &Path, suffix: &str) -> bool {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let numbered = stem
        .strip_suffix(')')
        .and_then(|s| s.rsplit_once('('))
        .filter(|(_, n)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        .map(|(head, _)| head);
    !suffix.is_empty() && (stem.ends_with(suffix) || numbered.is_some_and(|h| h.ends_with(suffix)))
}

/// Paths in pasted text: one per line, with or without quotes (Windows' "Copy as path"), or as file:// URIs (file
/// managers on Linux).
pub fn pasted_paths(text: &str) -> Vec<PathBuf> {
    text.lines()
        .map(|l| l.trim().trim_matches('"').trim())
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| match l.strip_prefix("file://") {
            // file:///home/x or file://localhost/home/x
            Some(rest) => PathBuf::from(percent_decode(
                rest.strip_prefix("localhost").unwrap_or(rest),
            )),
            None => PathBuf::from(l),
        })
        .collect()
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = |c: u8| (c as char).to_digit(16);
        if b[i] == b'%' && i + 2 < b.len() {
            if let (Some(h), Some(l)) = (hex(b[i + 1]), hex(b[i + 2])) {
                out.push((h * 16 + l) as u8);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub fn cores() -> usize {
    std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
}

/// The number of cores the core uses for "Automatic": half of them, at least one.
pub fn auto_threads() -> usize {
    (cores() / 2).max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pasted_text_becomes_paths() {
        let got = pasted_paths(
            "\"C:\\Comics\\One.cbz\"\nfile:///home/e/My%20Comics/Two.cbr\n\n# comment\nfile://localhost/tmp/x.zip\n/a/b.epub",
        );
        let want: Vec<PathBuf> = [
            "C:\\Comics\\One.cbz",
            "/home/e/My Comics/Two.cbr",
            "/tmp/x.zip",
            "/a/b.epub",
        ]
        .iter()
        .map(PathBuf::from)
        .collect();
        assert_eq!(got, want);
        assert_eq!(
            percent_decode("a%2"),
            "a%2",
            "a cut escape is kept as it is"
        );
        assert_eq!(percent_decode("%C3%A8"), "è");
    }

    #[test]
    fn events_move_an_item_through_its_states() {
        let mut items = vec![Item::new(PathBuf::from("/x/a.cbz"))];
        let key = items[0].key.clone();
        assert!(apply(
            &mut items,
            ProgressEvent::ZipStarted {
                path: key.clone(),
                image_count: 2
            }
        ));
        apply(
            &mut items,
            ProgressEvent::ImageDone {
                zip_path: key.clone(),
                image_index: 1,
                total: 2,
            },
        );
        assert_eq!(items[0].state, State::Working { done: 1, total: 2 });
        apply(
            &mut items,
            ProgressEvent::ZipDone {
                path: key.clone(),
                output_path: "/x/a_new.cbz".into(),
                input_bytes: 10,
                output_bytes: 4,
                static_webp_dimension_limit_retained: 0,
            },
        );
        assert!(items[0].state.finished());
        assert!(!apply(
            &mut items,
            ProgressEvent::ZipSkipped {
                path: "/nope".into(),
                reason: String::new()
            }
        ));
    }

    #[test]
    fn a_folder_adds_its_archives_once_and_refuses_the_rest() {
        let dir = std::env::temp_dir().join("pressa-test-add");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        for f in [
            "b.cbz",
            "a.CBR",
            "notes.txt",
            "sub/c.epub",
            "b_new.cbz",
            "sub/c_new(2).cbz",
        ] {
            std::fs::write(dir.join(f), b"x").unwrap();
        }
        let mut items = Vec::new();
        assert_eq!(
            add(
                &mut items,
                vec![dir.clone(), dir.join("notes.txt"), dir.join("b.cbz")],
                "_new"
            ),
            1
        );
        let names: Vec<_> = items
            .iter()
            .map(|i| i.path.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            names,
            ["a.CBR", "b.cbz", "c.epub"],
            "earlier outputs stay out"
        );
        add(&mut items, vec![dir.join("b_new.cbz")], "_new");
        assert_eq!(items.len(), 4, "a file chosen on its own goes in");
        assert!(!is_output(Path::new("x(2).cbz"), ""));
        assert!(!is_output(Path::new("Vol (1).cbz"), "_new"));
    }
}
