// What Linux is asked in its own way, for the runner.
use std::fs::File;
use std::io;
use std::os::fd::AsRawFd;

/// The fields of /proc/PID/stat after the name: [0] is the state, [1] the parent, [2] the group, [4] the terminal, [19] the start.
fn stat(pid: i32) -> Option<Vec<String>> {
    let s = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    Some(s[s.rfind(')')? + 1..].split_whitespace().map(String::from).collect())
}

/// When a process started, in microseconds, to a hundredth of a second. None for a zombie, as on the Mac.
pub fn start_time(pid: i32) -> Option<u64> {
    let f = stat(pid).filter(|f| f[0] != "Z")?;
    let s = std::fs::read_to_string("/proc/stat").ok()?;
    let boot: u64 = s.lines().find_map(|l| l.strip_prefix("btime "))?.parse().ok()?;
    Some(boot * 1_000_000 + f[19].parse::<u64>().ok()? * 10_000)
}

/// The 2 numbers of it that the runner asks for, by the names they have on a Mac.
pub struct Used {
    pub ri_resident_size: u64,
    pub ri_phys_footprint: u64,
}

pub fn proc_state(pid: i32) -> String {
    stat(pid).map(|f| f[0].clone()).map(|s| if s == "Z" || s == "T" { s } else { "S".into() }).unwrap_or_default()
}

pub fn rusage(pid: i32) -> Option<Used> {
    let s = std::fs::read_to_string(format!("/proc/{pid}/statm")).ok()?;
    let n = s.split_whitespace().nth(1)?.parse::<u64>().ok()? * 4096;
    Some(Used { ri_resident_size: n, ri_phys_footprint: n })
}

pub fn fd_count(pid: i32) -> i64 {
    std::fs::read_dir(format!("/proc/{pid}/fd")).map_or(0, |d| d.count() as i64)
}

pub fn thread_count(pid: i32) -> i64 {
    std::fs::read_dir(format!("/proc/{pid}/task")).map_or(0, |d| d.count() as i64)
}

/// Direct child pids of pid.
pub fn children(pid: i32) -> Vec<i32> {
    let all = std::fs::read_dir("/proc").into_iter().flatten().flatten().filter_map(|e| e.file_name().to_str()?.parse::<i32>().ok());
    all.filter(|p| stat(*p).is_some_and(|f| f[1].parse() == Ok(pid))).collect()
}

/// Not measured on Linux: the bench is for a Mac.
pub fn usage(_: i32) -> (f64, f64) {
    (0.0, 0.0)
}

/// Not measured on Linux: the bench is for a Mac.
pub fn work(_: i32) -> [f64; 2] {
    [0.0, 0.0]
}

/// Lets the program's side of a pty be opened, 0 if that went well.
pub fn unlock(m: &File) -> i32 {
    let off = 0i32;
    // SAFETY: TIOCSPTLCK reads one int.
    unsafe { libc::ioctl(m.as_raw_fd(), libc::TIOCSPTLCK, &off) }
}

pub fn device(m: &File) -> io::Result<String> {
    let mut n = 0u32;
    // SAFETY: TIOCGPTN writes one number.
    if unsafe { libc::ioctl(m.as_raw_fd(), libc::TIOCGPTN, &mut n) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(format!("/dev/pts/{n}"))
}
