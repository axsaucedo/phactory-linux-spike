// What ph keeps, forced to the disk. A written file is safe from a ph that dies, but for some seconds not from a Mac that loses
// its power. Forcing takes 15 ms and at times half a second, so a thread does it, for all files together and once a second at most.
use std::collections::BTreeSet;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

/// Behind the name of the layout: the last one that is known to be on the disk whole. It is taken when the layout cannot be read (core/saved.rs).
pub const GOOD: &str = ".good";

/// How many times it was done, for `state`: nothing else can be seen of it.
pub static FORCED: AtomicU64 = AtomicU64::new(0);

/// This file was just written: within about a second it is on the disk.
pub fn soon(path: &str) {
    static TO: OnceLock<Sender<PathBuf>> = OnceLock::new();
    let to = TO.get_or_init(|| {
        let (tx, rx) = channel();
        std::thread::spawn(move || force(&rx));
        tx
    });
    let _ = to.send(path.into());
}

fn force(rx: &Receiver<PathBuf>) {
    let mut said = String::new();
    while let Ok(first) = rx.recv() {
        std::thread::sleep(Duration::from_secs(1));
        let files: BTreeSet<PathBuf> = std::iter::once(first).chain(rx.try_iter()).collect();
        // The folder after its files: it has the new name of each.
        let folders: BTreeSet<&Path> = files.iter().filter_map(|f| f.parent()).collect();
        for f in files.iter().filter(|f| f.ends_with("layout.json")) {
            keep_good(f);
        }
        for f in files.iter().map(PathBuf::as_path).chain(folders) {
            // ph kill-server takes the layout away.
            if let Err(e) = File::open(f).and_then(|f| f.sync_all()).or_else(|e| if e.kind() == std::io::ErrorKind::NotFound { Ok(()) } else { Err(e) }) {
                let now = format!("ph: cannot force {} to the disk: {e}", f.display());
                if now != said {
                    eprintln!("{now}");
                    said = now;
                }
            }
        }
        FORCED.fetch_add(1, Relaxed);
    }
}

/// A copy and no link: whoever writes into the layout itself, as `cp` does, would spoil both. It has its name only once it is on
/// the disk, so at any moment one of the two is whole.
fn keep_good(layout: &Path) {
    let (tmp, good) = (format!("{}{GOOD}.tmp", layout.display()), format!("{}{GOOD}", layout.display()));
    if std::fs::copy(layout, &tmp).and_then(|_| File::open(&tmp)?.sync_all()).is_ok() {
        let _ = std::fs::rename(&tmp, &good);
    }
}
