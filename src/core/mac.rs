// The Mac under all the panes: keeping it awake (`ph awake`), and saying so when it is in
// trouble, which is a need as that of a session but of no pane. Not here: what powers it
// (render.rs).
use super::{Core, Msg};
use super::pane::Pane;
use crate::state::State;
use crate::clock::Instant;
use crate::{index, proc, pty};
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::time::Duration;

/// How often macOS is told that somebody is there. Without that the screen saver comes and
/// locks the screen, whatever else is held; its shortest wait is a minute.
const THERE: Duration = Duration::from_secs(60);

/// How often its health is looked at.
const LOOK: Duration = Duration::from_secs(60);
/// The load that he and the phantom are told of. At 113 the suite
/// passes: "100 sounds like not that many", he said. The value waits for the research on what the load does to the Mac;
/// at 264 it was hard to use.
const BUSY: f64 = 200.0;
const LOGIN: &str = "ph lost your login: run `ph restart` in a new window";
/// The name of its notification, which is of no pane.
pub(super) const NO_PANE: &str = "+mac";

/// A process of ours, by its pid and start time.
pub(super) type Held = (i32, u64);

#[derive(Default)]
pub(super) struct Awake {
    /// `on`, `working` (only while an agent works), or empty for off.
    pub(super) mode: String,
    held: Option<Held>,
    /// When to say again that somebody is there.
    due: Option<Instant>,
}

pub(super) struct Health {
    /// What is wrong, `load` or `login`, the words for it, and since when.
    needs: Option<(&'static str, String, i64)>,
    /// How many looks in a row found nothing.
    fine: u8,
    due: Instant,
    /// A look has begun and not ended.
    looking: bool,
}

impl Default for Health {
    fn default() -> Self {
        Health { needs: None, fine: 0, due: Instant::now(), looking: false }
    }
}

impl Core {
    pub(super) fn health_due(&self) -> Option<Instant> {
        (!self.health.looking).then_some(self.health.due)
    }

    /// Look at the load and the login. Not here: macOS can take long to say who we are when
    /// it is busy, and nothing may hold up the core.
    pub(super) fn look_at_mac(&mut self) {
        if !self.health.looking && Instant::now() >= self.health.due {
            self.health.looking = true;
            let tx = self.tx.clone();
            std::thread::spawn(move || tx.send(Msg::Mac(proc::load().unwrap_or(0.0), proc::login())));
        }
    }

    pub(super) fn mac_is(&mut self, load: f64, login: bool) {
        (self.health.looking, self.health.due) = (false, Instant::now() + LOOK);
        // The same minute serves for the sessions: no clock of their own.
        self.find_hanging();
        let wrong = if !login {
            Some(("login", LOGIN.to_string()))
        } else if load > BUSY {
            Some(("load", format!("the load reached {load:.0}: stop some of the work, or everything here gets slow")))
        } else {
            None
        };
        let was = self.health.needs.as_ref().map(|n| n.0);
        match wrong {
            None => {
                self.health.fine = self.health.fine.saturating_add(1);
                // The load goes up and down, a login does not.
                if was == Some("load") && self.health.fine < 2 {
                    return;
                }
                self.health.needs = None;
            }
            Some((what, says)) => {
                self.health.fine = 0;
                if was == Some(what) {
                    return;
                }
                self.log(serde_json::json!({"mac": what, "load": load}));
                self.mac_event(says.clone());
                self.health.needs = Some((what, says, index::now()));
            }
        }
        self.match_mac();
        self.dirty = true;
    }

    /// What is wrong, by one word, and in words.
    pub(super) fn mac_trouble(&self) -> Option<(&'static str, &str)> {
        self.health.needs.as_ref().map(|n| (n.0, n.1.as_str()))
    }

    /// What the Mac needs him for, and since when.
    pub(super) fn mac_needs(&self) -> Option<(&str, i64)> {
        self.health.needs.as_ref().map(|n| (n.1.as_str(), n.2))
    }

    pub(super) fn awake_due(&self) -> Option<Instant> {
        self.awake.due
    }

    pub(super) fn is_awake(&self) -> bool {
        self.awake.held.is_some()
    }

    /// Hold the Mac awake or let it go, as he has set it.
    pub(super) fn keep_awake(&mut self) {
        // What an agent has left running is its work too, and would not wake a Mac that sleeps.
        let works = |p: &Pane| p.state == State::Working || p.behind > 0;
        let want = self.shutting.is_none() && (self.awake.mode == "on" || self.awake.mode == "working" && self.panes.values().any(works));
        let was = self.is_awake();
        if !want {
            self.awake.due = None;
            self.awake.held.take().into_iter().for_each(let_go);
        } else if self.awake.due.is_none_or(|t| Instant::now() >= t) {
            // Somebody may have ended it.
            if self.awake.held.is_none_or(|(pid, start)| proc::start_time(pid) != Some(start)) {
                self.awake.held = caffeinate(&["-dimsu", "-w", &std::process::id().to_string()]);
            }
            caffeinate(&["-u", "-t", "10"]);
            self.awake.due = Some(Instant::now() + THERE);
        }
        self.dirty |= was != self.is_awake();
    }

    /// `ph awake`: with a word it is set, and kept with the other settings.
    pub(super) fn change_awake(&mut self, word: &str) -> Result<&'static str, String> {
        match word {
            "" => {}
            "off" => self.awake.mode.clear(),
            "on" | "working" => self.awake.mode = word.into(),
            _ => return Err(format!("{word:?} is not on, off or working")),
        }
        self.keep_awake();
        Ok(match (self.awake.mode.as_str(), self.is_awake()) {
            ("", _) => "off",
            (_, false) if self.awake.due.is_some() => "caffeinate does not start, so the Mac may sleep: see daemon.log in ph's folder",
            ("on", _) => "on",
            (_, true) => "working: an agent works, so the Mac stays awake",
            _ => "working: no agent works, so the Mac may sleep",
        })
    }
}

/// Start `caffeinate`, or for the tests the program that PH_CAFFEINATE names. With `-w PID`
/// it ends with that process, also when ph dies.
pub(super) fn caffeinate(args: &[&str]) -> Option<Held> {
    let none = Stdio::null;
    let program = std::env::var_os("PH_CAFFEINATE").unwrap_or("/usr/bin/caffeinate".into());
    let c = Command::new(program).args(args).process_group(0).stdin(none()).stdout(none()).stderr(none()).spawn();
    let pid = c.inspect_err(|e| eprintln!("ph: cannot keep the Mac awake: {e}")).ok()?.id() as i32;
    Some((pid, proc::start_time(pid)?))
}

/// With SIGKILL: it has inherited the daemon's mask, in which SIGTERM is blocked. macOS
/// forgets what a process held once that is gone.
pub(super) fn let_go((pid, start): Held) {
    if proc::start_time(pid) == Some(start) {
        pty::kill_group(pid, libc::SIGKILL);
    }
}
