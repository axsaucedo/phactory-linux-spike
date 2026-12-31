// tmux as the reference for copy mode, as ADR-002 asks wherever tmux can do
// the same thing:
//
//   tmuxcopy NAME COLS ROWS FILE keys...
//
// starts tmux on a private server (-L, no config file, vi copy mode, no
// status line) with one COLS x ROWS pane that shows FILE from the run's
// folder, enters copy mode, sends the keys, and keeps what tmux copied as
// the key NAME, with one trailing newline dropped as the owner's copy
// binding does. An expect can then compare: `expect buffer=$NAME`. A search
// is one token, /text or ?text, where ours types `/ t e x t Enter`.
use crate::daemon::{Daemon, run_dir, sleep_ms};
use ph_tools::lossy;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

/// Which server is the current one. Each new server has a socket of its own,
/// because one started right after `kill-server` on the same socket can
/// reach the old one while it is still going ("server exited unexpectedly").
static SERVER: AtomicUsize = AtomicUsize::new(0);

fn server_sock() -> String {
    format!("{}/tmux-{}", run_dir(), SERVER.load(Ordering::SeqCst))
}

/// Stop the current server, and use a new one from now on.
pub fn kill_server() {
    let _ = tmux(&["kill-server"]);
    SERVER.fetch_add(1, Ordering::SeqCst);
}

/// At the end of a run: a tmux server outlives its socket file, so it is
/// stopped first.
pub fn end_tmux() {
    if std::path::Path::new(&server_sock()).exists() {
        kill_server();
    }
}

/// tmux on a private server in the run's folder, never the owner's.
pub fn tmux_command(args: &[&str]) -> Command {
    let mut cmd = Command::new("tmux");
    cmd.args(["-S", &server_sock(), "-f", "/dev/null"]).args(args).stdin(Stdio::null());
    for (k, _) in std::env::vars_os().filter(|(k, _)| k.to_string_lossy().starts_with("TMUX")) {
        cmd.env_remove(k);
    }
    cmd
}

/// Runs it; Err holds what it printed.
pub fn tmux(args: &[&str]) -> Result<String, String> {
    let o = tmux_command(args).output().map_err(|e| e.to_string())?;
    let text = lossy(&[o.stdout, o.stderr].concat());
    if o.status.success() { Ok(text) } else { Err(text) }
}

impl Daemon {
    pub fn tmux_copy(&self, name: &str, cols: i64, rows: i64, file: &str, keys: &[String]) -> Result<(), String> {
        let r = self.tmux_copied(cols, rows, file, keys);
        kill_server();
        self.extra.lock().unwrap().insert(name.into(), r?);
        Ok(())
    }

    fn tmux_copied(&self, cols: i64, rows: i64, file: &str, keys: &[String]) -> Result<String, String> {
        let path = format!("{}/{file}", self.dir);
        let show = format!("sh -c 'cat {path}; exec sleep 600'");
        let (cols, rows) = (cols.to_string(), rows.to_string());
        let start = ["new-session", "-d", "-x", &cols, "-y", &rows, &show, ";", "set", "-g", "status", "off", ";", "set", "-g", "mode-keys", "vi"];
        tmux(&start).map_err(|e| format!("tmux would not start: {e}"))?;
        let text = lossy(&std::fs::read(&path).unwrap_or_default());
        let last = text.trim_end_matches('\n').rsplit('\n').next().unwrap_or("").trim_end_matches(' ');
        let end = Instant::now() + Duration::from_secs(3);
        while !tmux(&["capture-pane", "-p", "-S", "-"]).is_ok_and(|out| out.contains(last)) {
            if Instant::now() > end {
                return Err(format!("tmux never showed {file}"));
            }
            sleep_ms(20);
        }
        let _ = tmux(&["copy-mode"]);
        for k in keys {
            // tmux's own / and ? need a client to type into, so a search is
            // one token here: /text or ?text, sent as the copy-mode command.
            let r = match k.split_at_checked(1) {
                Some(("/", text)) if !text.is_empty() => tmux(&["send-keys", "-X", "search-forward-text", text]),
                Some(("?", text)) if !text.is_empty() => tmux(&["send-keys", "-X", "search-backward-text", text]),
                _ => tmux(&["send-keys", k]),
            };
            r.map_err(|e| format!("tmux send-keys {k}: {e}"))?;
        }
        let out = tmux(&["show-buffer"]).unwrap_or_else(|e| e);
        Ok(out.strip_suffix('\n').unwrap_or(&out).into())
    }
}
