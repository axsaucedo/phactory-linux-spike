// The commands that sessions run: a line in the log when one has ended, with the session, how long it ran and the name of its program.
// Never an argument, which may hold a password. ph looks every few seconds, while an agent works or a command that it saw still runs, so one
// that is shorter than that is not seen, and a time can be too long by as much. How it ended is not known here: only its parent hears that.
use super::saved::is_shell;
use super::Core;
use crate::clock::{self, Instant};
use crate::proc;
use crate::state::State;
use std::time::Duration;

const LOOK: Duration = Duration::from_secs(5);
/// One session has no more of them at once that ph follows.
const MANY: usize = 50;
/// One that ph saw as it began has no words yet. The next look has them.
const NAMELESS: &str = "a program";

struct Command {
    pane: String,
    pid: i32,
    /// As `proc::start_time` says it: a pid is used again.
    start: u64,
    program: String,
}

#[derive(Default)]
pub(super) struct Commands {
    all: Vec<Command>,
    looked: Option<Instant>,
}

/// What a command is called: a shell and `ph heavy` only run another program, which is the one to name.
fn program(pid: i32, deep: usize) -> String {
    let argv = proc::argv(pid);
    // A program can write what it likes over its own first word.
    let plain = |w: &&str| !w.is_empty() && w.len() <= 40 && w.chars().all(|c| c.is_ascii_alphanumeric() || "-_.+".contains(c));
    let own = argv.first().and_then(|w| w.split_whitespace().next()?.rsplit('/').next()).filter(plain).unwrap_or(NAMELESS).to_string();
    let runs = is_shell(&argv[..argv.len().min(1)]) || own.starts_with("ph") && argv.get(1).is_some_and(|a| a == "heavy");
    let below = if runs && deep > 0 { proc::children(pid).first().copied() } else { None };
    below.map_or(own, |c| program(c, deep - 1))
}

impl Core {
    pub(super) fn commands_due(&self) -> Option<Instant> {
        let works = !self.commands.all.is_empty() || self.panes.values().any(|p| p.state == State::Working);
        (works && self.shutting.is_none()).then(|| self.commands.looked.map_or_else(Instant::now, |t| t + LOOK))
    }

    pub(super) fn see_to_commands(&mut self) {
        if self.commands_due().is_none_or(|t| Instant::now() < t) {
            return;
        }
        self.commands.looked = Some(Instant::now());
        let (over, runs): (Vec<Command>, Vec<Command>) = std::mem::take(&mut self.commands.all).into_iter().partition(|c| proc::start_time(c.pid) != Some(c.start));
        self.commands.all = runs;
        for c in over {
            let ran = clock::epoch() - (c.start / 1_000_000) as i64;
            self.log(serde_json::json!({"pane": c.pane, "command": c.program, "seconds": ran}));
        }
        let mut new = Vec::new();
        for p in self.panes.values().filter(|p| p.state == State::Working && p.pid > 0) {
            // The agent and its helpers are one job, and what it runs for a turn has a job of its own.
            let job: Vec<i32> = self.fg_job(p).into_iter().map(|j| j.0).collect();
            for pid in job.iter().flat_map(|j| proc::children(*j)).filter(|c| !job.contains(c)).take(MANY) {
                if let Some(start) = proc::start_time(pid) {
                    new.push(Command { pane: p.name.clone(), pid, start, program: program(pid, 5) });
                }
            }
        }
        for c in new {
            match self.commands.all.iter_mut().find(|o| (o.pid, o.start) == (c.pid, c.start)) {
                // The first program that its shell ran, and not the last of a row of them.
                // Nor the `ph heavy` that waited its turn before it had one.
                Some(o) if is_shell(std::slice::from_ref(&o.program)) || o.program == NAMELESS || ["ph", "ph-dev"].contains(&o.program.as_str()) => o.program = c.program,
                Some(_) => {}
                None => self.commands.all.push(c),
            }
        }
    }
}
