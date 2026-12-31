// `ph heavy COMMAND`: a build or a test suite that leaves the Mac usable for all the sessions that share it. It waits until the Mac
// has room, takes one of a few places, and then runs the command here, at a low priority. The daemon has no part in it.
//
// Room is both: enough of the processor idle now, and a load that is not too high. The load alone also counts services of macOS that
// wait, and held all back with half of the processor idle. Two idle seconds alone say nothing of what a suite does ten seconds
// later: that has let several suites and builds in within minutes, and the load went far too high.
//
// The places are files in ph's folder that are locked with flock, as lockf(1) does it. So a script that takes them by the same rule
// counts together with ph, if `heavy` there is a link to its folder.
use crate::{client, clock, proc};
use std::fs::{DirEntry, File};
use std::os::unix::process::ExitStatusExt;
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Above this load nothing begins.
const MOST: u64 = 120;
/// How many run at once on the whole Mac below a load; above the last one it is a single one.
const PLACES: [(u64, usize); 2] = [(40, 3), (80, 2)];
/// So much of the processor has to be idle, in percent.
const IDLE: u64 = 40;
/// What macOS calls critical of its memory (kern.memorystatus_vm_pressure_level).
const CRITICAL: u64 = 4;
/// As often as such a script looks: who looks more often would always be first.
const AGAIN: u64 = 8000;

/// So often one looks whether it is its turn, which costs nothing.
const TURN: u64 = 2000;
/// Three times as long as it takes between two looks, on a busy Mac too.
const STALE: Duration = Duration::from_secs(30);
/// The ticket of somebody who is dead is taken away then.
const OLD: Duration = Duration::from_secs(3600);

/// Runs it and gives back how it ended, a signal as a shell says it.
pub fn heavy(cmd: &[String]) -> Result<i32, String> {
    let set = |name: &str| std::env::var(name).ok().filter(|v| !v.is_empty());
    // From outside the rule can only be made stricter: many calls carry a number of before.
    let number = |name: &str, usual: u64| set(name).map_or(Ok(usual), |v| v.parse().map(|n: u64| n.min(usual)).map_err(|_| format!("{name} is {v:?} and not a number")));
    let (most, slots) = (number("HEAVY_LOAD", MOST)?, number("HEAVY_SLOTS", u64::MAX)? as usize);
    let dir = set("HEAVY_DIR").unwrap_or_else(|| format!("{}/heavy", client::dir()));
    std::fs::create_dir_all(format!("{dir}/next")).map_err(|e| format!("cannot make {dir}/next: {e}"))?;
    // A whole suite starts hundreds of programs by itself. Those of ph are known by their name.
    let suite = set("HEAVY_SUITE").is_some() || cmd.iter().any(|w| ["test-all", "battery", "crash"].contains(&w.as_str()));
    let want = if suite { 2 } else { 1 };
    // What was said of the file `calm`, if anything was said at all: once more when that changes.
    let mut said = None;
    let one = if suite { Some(only(&dir, &mut said)?) } else { None };
    let ticket = Ticket::new(&dir);
    // Held until the command has ended. The command itself does not get them, or a server
    // that it leaves behind would keep the place.
    let _held = loop {
        let load = proc::load().unwrap_or(0.0) as u64;
        let (calm, few, idle, held) = calm(&dir).unwrap_or((MOST, usize::MAX, IDLE, String::new()));
        let places = PLACES.iter().find(|p| load < p.0).map_or(1, |p| p.1).min(slots.max(want)).min(few);
        // Everybody waits for those who came before. But who waits for more than those behind it would, a suite for a lower load or for
        // two places where there is one, and one with a limit of its own, does not hold them up meanwhile.
        let turn = ticket.is_first(places >= want && most == MOST && slots >= PLACES[0].1);
        let why = if turn { no_room(load, most.min(calm), idle, suite) } else { Some("others came before it".into()) };
        let why = match why {
            None => match free(&dir, places, want)? {
                Some(held) => break (one, held),
                None => format!("{} at this load {} taken", if places == 1 { "the one place".into() } else { format!("the {places} places") }, if places == 1 { "is" } else { "are" }),
            },
            Some(why) => why,
        };
        if said.as_ref() != Some(&held) {
            eprintln!("ph heavy: waiting, {why}{held}");
            said = Some(held);
        }
        std::thread::sleep(clock::paced(if turn { AGAIN } else { TURN }));
    };
    drop(ticket);
    let mut run = Command::new("/usr/bin/nice");
    run.args(["-n", "10"]);
    #[cfg(target_os = "macos")]
    run.args(["/usr/sbin/taskpolicy", "-c", "utility"]);
    run.args(cmd).env_remove("HEAVY_SUITE").env_remove("HEAVY_LOAD").env_remove("HEAVY_SLOTS");
    for (name, two) in [("CARGO_BUILD_JOBS", "2"), ("MAKEFLAGS", "-j2")] {
        run.env(name, set(name).unwrap_or(two.into()));
    }
    let how = run.status().map_err(|e| format!("cannot run {}: {e}", cmd[0]))?;
    Ok(how.code().unwrap_or(128 + how.signal().unwrap_or(0)))
}

/// While the host user works at the Mac, or somebody measures, a file `calm` beside the places can hold more back: `50 1` is no start above a
/// load of 50, and one at a time. What may follow: first a number, how much of the processor has to be idle; then `22:47Z`, when that is
/// over, in UTC, and for whom it is. It is read at each look, so it counts at once, and so does that it is gone. The last is what those who wait are told.
fn calm(dir: &str) -> Option<(u64, usize, u64, String)> {
    let path = format!("{dir}/calm");
    let text = std::fs::read_to_string(&path).ok()?;
    let mut words = text.split_whitespace();
    let (most, few) = (words.next()?.parse().ok()?, words.next()?.parse().ok()?);
    let (mut idle, mut until, mut whom) = (IDLE, String::new(), Vec::new());
    for (i, w) in words.enumerate() {
        if let Some(end) = clock(w) {
            let secs = |t: SystemTime| t.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
            let wrote = std::fs::metadata(&path).ok()?.modified().map_or(0, secs);
            // The next such time after it was written. One that is over 20 hours ahead was past already, and holds nobody for a day.
            let left = (end + 86400 - wrote % 86400) % 86400;
            if left > 72000 || secs(SystemTime::now()) >= wrote + left {
                return None;
            }
            until = format!(" until {w}");
        } else if w.contains(':') {
            // It holds on, as one without an end, and says so.
            until = format!(" with no end that can be read, {w},");
        } else if i == 0 && let Ok(n) = w.parse() {
            idle = n;
        } else {
            whom.push(w);
        }
    }
    let whom = if whom.is_empty() { String::new() } else { format!(", for {}", whom.join(" ")) };
    Some((most, few, idle, format!(", held back{until} by the file calm{whom}")))
}

/// `22:47Z` as the second of its day.
fn clock(w: &str) -> Option<u64> {
    let (h, m) = w.strip_suffix('Z')?.split_once(':')?;
    let two = |n: &str, most: u64| n.parse::<u64>().ok().filter(|v| n.len() == 2 && *v < most);
    Some(two(h, 24)? * 3600 + two(m, 60)? * 60)
}

/// Why nothing may begin now, if so. A Mac that cannot tell holds nothing back.
fn no_room(load: u64, most: u64, least: u64, suite: bool) -> Option<String> {
    let below = PLACES[1].0;
    if load > most {
        return Some(format!("the load is {load}, above {most}"));
    }
    if suite && load >= below {
        return Some(format!("the load is {load}, and a whole suite begins below {below}"));
    }
    // This one takes two seconds, so it comes after what is known at once.
    let idle = proc::idle().unwrap_or(100);
    if idle < least {
        return Some(format!("{idle}% of the processor is idle, and it takes {least}%"));
    }
    proc::pressure().filter(|p| *p >= CRITICAL).map(|_| "macOS calls its memory critical".into())
}

fn open(path: &str) -> Result<File, String> {
    File::options().create(true).append(true).open(path).map_err(|e| format!("cannot open {path}: {e}"))
}

/// A place in the queue: a file `next/SECONDS.PID` beside the places, touched at each look. The first by name has the turn. One that was
/// not touched for `STALE` is of somebody who is dead, and counts no more. Not a lock: macOS wakes those who wait at one in any order.
struct Ticket(PathBuf);

impl Ticket {
    fn new(dir: &str) -> Ticket {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
        Ticket(format!("{dir}/next/{now}.{}", std::process::id()).into())
    }

    /// Whether nobody came before it who still waits. The others see it if it is `shown`, and by its name since when it waits. A
    /// folder that cannot be read holds nobody back.
    fn is_first(&self, shown: bool) -> bool {
        let _ = if shown { std::fs::write(&self.0, "") } else { std::fs::remove_file(&self.0) };
        let Some(all) = self.0.parent().and_then(|d| std::fs::read_dir(d).ok()) else { return true };
        let age = |e: DirEntry| Some((e.path(), e.metadata().ok()?.modified().ok()?.elapsed().unwrap_or_default()));
        let all: Vec<(PathBuf, Duration)> = all.flatten().filter_map(age).collect();
        all.iter().filter(|t| t.1 > OLD).for_each(|t| _ = std::fs::remove_file(&t.0));
        !all.iter().any(|t| t.0 < self.0 && t.1 < STALE)
    }
}

impl Drop for Ticket {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// There is one whole suite at a time.
fn only(dir: &str, said: &mut Option<String>) -> Result<File, String> {
    let path = format!("{dir}/suite.lock");
    let f = open(&path)?;
    if f.try_lock().is_err() {
        eprintln!("ph heavy: waiting, another whole suite runs or waits");
        *said = Some(String::new());
        f.lock().map_err(|e| format!("cannot lock {path}: {e}"))?;
    }
    Ok(f)
}

/// So many of the places that nobody has, now ours, or none.
fn free(dir: &str, places: usize, want: usize) -> Result<Option<Vec<File>>, String> {
    let mut held = Vec::new();
    for n in 1..=places {
        let f = open(&format!("{dir}/slot.{n}"))?;
        if f.try_lock().is_ok() {
            held.push(f);
        }
        if held.len() == want {
            return Ok(Some(held));
        }
    }
    Ok(None)
}
