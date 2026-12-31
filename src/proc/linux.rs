// How Linux is asked about processes and about itself, for proc.rs: by the files in /proc.
use std::time::Duration;

pub fn start_time(pid: i32) -> Option<u64> {
    if pid <= 0 { None } else { since(pid) }
}

/// The fields of /proc/PID/stat after the name: [0] is the state, [1] the parent, [2] the group, [4] the terminal, [19] the start.
fn stat(pid: i32) -> Option<Vec<String>> {
    let s = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    Some(s[s.rfind(')')? + 1..].split_whitespace().map(String::from).collect())
}

/// When a process started, in microseconds, to a hundredth of a second. None for a zombie, as on the Mac.
fn since(pid: i32) -> Option<u64> {
    let f = stat(pid).filter(|f| f[0] != "Z")?;
    let s = std::fs::read_to_string("/proc/stat").ok()?;
    let boot: u64 = s.lines().find_map(|l| l.strip_prefix("btime "))?.parse().ok()?;
    Some(boot * 1_000_000 + f[19].parse::<u64>().ok()? * 10_000)
}

/// When a process began, for a comparison with the times of files. `start_time` is up to a second early here, since the kernel gives
/// the start of the machine in whole seconds, but it's the same at each look, which this is not.
pub fn began(pid: i32) -> Option<std::time::SystemTime> {
    let ticks: u64 = stat(pid).filter(|f| f[0] != "Z")?[19].parse().ok()?;
    let mut up = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: it writes one timespec of ours.
    unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut up) };
    let ago = Duration::new(up.tv_sec as u64, up.tv_nsec as u32).saturating_sub(Duration::from_millis(ticks * 10));
    std::time::SystemTime::now().checked_sub(ago)
}

pub fn parent(pid: i32) -> i32 {
    stat(pid).and_then(|f| f[1].parse().ok()).unwrap_or(0)
}

pub fn tty(pid: i32) -> Option<u32> {
    stat(pid)?[4].parse::<i32>().ok().map(|n| n as u32)
}

pub fn input(pid: i32) -> Option<u32> {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata(format!("/proc/{pid}/fd/0")).ok().map(|m| m.rdev() as u32)
}

pub fn path(pid: i32) -> String {
    std::fs::read_link(format!("/proc/{pid}/exe")).map(|p| p.to_string_lossy().trim_end_matches(" (deleted)").to_string()).unwrap_or_default()
}

pub fn name(pid: i32) -> String {
    // As macOS says it: the file that runs, so "bash" for an sh that is one, and a script's own name where that was started by it.
    // `comm` is cut after 15 letters, and is all there is of another user's.
    let last = |s: &str| s.rsplit('/').next().unwrap_or_default().to_string();
    let comm = std::fs::read_to_string(format!("/proc/{pid}/comm")).map(|s| s.trim_end().to_string()).unwrap_or_default();
    let file = last(&path(pid));
    if file.is_empty() || file.starts_with(&comm) {
        return if file.is_empty() { comm } else { file };
    }
    // The kernel puts the program of its first line, and what else stands there, before the script.
    args_env(pid).1.iter().skip(1).take(2).map(|a| last(a)).find(|a| *a == comm || comm.len() == 15 && a.starts_with(&comm)).unwrap_or(file)
}

/// The kernel has no list by group, so all processes are asked once, and what they said counts for 5 ms: ph asks for the group of each
/// pane in a row, and with 100 panes that was 100 times all.
pub fn group(pgid: i32) -> Vec<i32> {
    use std::{cell::RefCell, time::Instant};
    thread_local!(static ALL: RefCell<Option<(Instant, Vec<(i32, i32)>)>> = const { RefCell::new(None) });
    ALL.with_borrow_mut(|all| {
        if all.as_ref().is_none_or(|a| a.0.elapsed() > Duration::from_millis(5)) {
            let pids = std::fs::read_dir("/proc").into_iter().flatten().flatten().filter_map(|e| e.file_name().to_str()?.parse::<i32>().ok());
            // SAFETY: getpgid only asks, and says -1 of a process that is gone.
            *all = Some((Instant::now(), pids.map(|p| (p, unsafe { libc::getpgid(p) })).collect()));
        }
        all.iter().flat_map(|a| &a.1).filter(|p| p.1 == pgid).map(|p| p.0).collect()
    })
}

pub fn children(pid: i32) -> Vec<i32> {
    let threads = std::fs::read_dir(format!("/proc/{pid}/task")).into_iter().flatten().flatten();
    threads.flat_map(|t| std::fs::read_to_string(t.path().join("children")).unwrap_or_default().split_whitespace().filter_map(|p| p.parse().ok()).collect::<Vec<_>>()).collect()
}

pub fn args_env(pid: i32) -> (usize, Vec<String>) {
    let read = |what: &str| -> Vec<String> {
        let b = std::fs::read(format!("/proc/{pid}/{what}")).unwrap_or_default();
        let b = b.strip_suffix(&[0]).unwrap_or(&b);
        if b.is_empty() { Vec::new() } else { b.split(|c| *c == 0).map(|s| String::from_utf8_lossy(s).into_owned()).collect() }
    };
    let mut all = read("cmdline");
    let argc = all.len();
    all.extend(read("environ"));
    (argc, all)
}

pub fn cwd(pid: i32) -> Option<String> {
    std::fs::read_link(format!("/proc/{pid}/cwd")).ok().map(|p| p.to_string_lossy().into_owned())
}

pub fn open_files(pid: i32) -> Vec<String> {
    let all = std::fs::read_dir(format!("/proc/{pid}/fd")).into_iter().flatten().flatten().filter_map(|e| std::fs::read_link(e.path()).ok());
    all.map(|p| p.to_string_lossy().into_owned()).filter(|p| p.starts_with('/')).collect()
}

pub fn idle() -> Option<u64> {
    let ticks = || {
        let s = std::fs::read_to_string("/proc/stat").ok()?;
        let n: Vec<u64> = s.lines().next()?.split_whitespace().skip(1).take(8).filter_map(|w| w.parse().ok()).collect();
        Some((*n.get(3)?, n.iter().sum::<u64>()))
    };
    let was = ticks()?;
    std::thread::sleep(Duration::from_secs(2));
    let now = ticks()?;
    Some((now.0 - was.0) * 100 / (now.1 - was.1).max(1))
}

pub fn pressure() -> Option<u64> {
    None // Linux has no such word for it.
}
