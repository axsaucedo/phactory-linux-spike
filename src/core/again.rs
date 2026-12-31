// ph comes back by itself after macOS ended it with the app that it was started from (ended.rs): it stops as for `ph restart`,
// and executes itself again once every program of its panes is gone. The pid stays, so what still ran would be its child
// and no orphan, nobody would end it, and a talk would run twice.
use super::{Core, Msg};
use crate::clock::Instant;
use crate::pty;
use std::os::unix::process::CommandExt;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;

/// The agents get the same signal, and some end before ph has its own: then the layout and who is in a turn are written
/// without them. So what is taken is as it was so long before. What he did in that time is lost.
const BEFORE: Duration = Duration::from_secs(3);
/// So long ph waits before it starts everything, in case the Mac shuts down after all and stops it for good.
const QUIET: Duration = Duration::from_secs(3);
/// For so long it waits for programs that have had SIGKILL.
const GONE: Duration = Duration::from_secs(5);

/// What the layout and working.jsonl said before they were written over, and until when that was so.
#[derive(Default)]
pub(super) struct Before(Vec<(std::time::Instant, String, Vec<u8>)>);

impl Before {
    pub(super) fn keep(&mut self, path: &str, text: Vec<u8>) {
        self.0.retain(|b| b.0.elapsed() < BEFORE);
        self.0.push((std::time::Instant::now(), path.into(), text));
    }
}

impl Core {
    /// The app ended.
    pub(super) fn app_ended(&mut self) {
        if self.shutting.is_some() {
            return;
        }
        eprintln!("ph: the app that ph was started from has ended; ph starts again");
        // The oldest of each file is what it said then.
        let mut done: Vec<String> = Vec::new();
        for (_, path, text) in std::mem::take(&mut self.before.0).into_iter().filter(|b| b.0.elapsed() < BEFORE) {
            if done.contains(&path) {
                continue;
            }
            let tmp = format!("{path}.tmp");
            if let Err(e) = std::fs::write(&tmp, &text).and_then(|_| std::fs::rename(&tmp, &path)) {
                eprintln!("ph: cannot put back {path}: {e}");
            }
            done.push(path);
        }
        (self.restarting, self.again) = (true, true);
        self.handle(Msg::Shutdown);
    }

    /// As the last thing: this process becomes the next daemon.
    pub(super) fn begin_again(&mut self, rx: &Receiver<Msg>) -> ! {
        self.keep_awake(); // lets go of the Mac
        let until = Instant::now() + QUIET;
        loop {
            match rx.recv_timeout(until.saturating_duration_since(Instant::now())) {
                Ok(Msg::Shutdown) => {
                    eprintln!("ph: stopped");
                    std::process::exit(0);
                }
                Ok(_) => {}
                Err(RecvTimeoutError::Timeout) => break,
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
        let until = Instant::now() + GONE;
        while !self.dying.is_empty() && Instant::now() < until {
            while let Some((pid, _)) = pty::reap() {
                self.dying.retain(|d| d.pid != pid);
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        for d in &self.dying {
            eprintln!("ph: the program of pane {} (pid {}) does not end", d.pane, d.pid);
        }
        let c = &self.cfg;
        let exe = std::env::current_exe().unwrap_or("ph".into());
        let e = std::process::Command::new(exe).args(["daemon", &c.sock_path, &c.state_path, &c.log_path, "restore"]).exec();
        eprintln!("ph: cannot start again: {e}");
        std::process::exit(1);
    }
}
