// What macOS is asked in its own way, for the runner.
use std::ffi::CStr;
use std::fs::File;
use std::io;
use std::os::fd::AsRawFd;

/// When a process started, in microseconds, from the kernel's own record
/// (no ps: a ps that reads other processes can hang on a busy machine, seen
/// for minutes with ps -E).
pub fn start_time(pid: i32) -> Option<u64> {
    // SAFETY: plain data, filled by a call that writes at most its size.
    let mut info: libc::proc_bsdinfo = unsafe { std::mem::zeroed() };
    let size = std::mem::size_of::<libc::proc_bsdinfo>() as i32;
    // SAFETY: a valid pointer and its size.
    let n = unsafe { libc::proc_pidinfo(pid, libc::PROC_PIDTBSDINFO, 0, (&raw mut info).cast(), size) };
    (n == size).then(|| info.pbi_start_tvsec * 1_000_000 + info.pbi_start_tvusec)
}

pub fn proc_state(pid: i32) -> String {
    let mut name = [libc::CTL_KERN, libc::KERN_PROC, libc::KERN_PROC_PID, pid];
    let mut info = [0u8; 1024]; // a kinfo_proc, of 648 bytes; p_stat is at 36
    let mut size = info.len();
    // SAFETY: four numbers, a buffer and its size, which is set to what was written.
    let r = unsafe { libc::sysctl(name.as_mut_ptr(), 4, info.as_mut_ptr().cast(), &mut size, std::ptr::null_mut(), 0) };
    match info[36] {
        _ if r != 0 || size == 0 => "",
        4 => "T",
        5 => "Z",
        _ => "S",
    }
    .into()
}

pub fn rusage(pid: i32) -> Option<libc::rusage_info_v2> {
    // SAFETY: plain data, filled by a call that writes one of it.
    unsafe {
        let mut r: libc::rusage_info_v2 = std::mem::zeroed();
        (libc::proc_pid_rusage(pid, libc::RUSAGE_INFO_V2, (&raw mut r).cast()) == 0).then_some(r)
    }
}

pub fn pidinfo<T>(pid: i32, what: i32) -> Option<T> {
    let size = size_of::<T>() as i32;
    // SAFETY: plain data, filled by a call that writes at most its size.
    unsafe {
        let mut t: T = std::mem::zeroed();
        (libc::proc_pidinfo(pid, what, 0, (&raw mut t).cast(), size) == size).then_some(t)
    }
}

pub fn fd_count(pid: i32) -> i64 {
    let mut all = vec![0u8; 4096 * libc::PROC_PIDLISTFD_SIZE as usize];
    // SAFETY: the call writes at most as many bytes as the buffer has.
    let n = unsafe { libc::proc_pidinfo(pid, libc::PROC_PIDLISTFDS, 0, all.as_mut_ptr().cast(), all.len() as i32) };
    (n / libc::PROC_PIDLISTFD_SIZE) as i64
}

pub fn thread_count(pid: i32) -> i64 {
    pidinfo::<libc::proc_taskinfo>(pid, libc::PROC_PIDTASKINFO).map_or(0, |t| t.pti_threadnum as i64)
}

/// Direct child pids of pid.
pub fn children(pid: i32) -> Vec<i32> {
    let mut all = vec![0i32; 8192];
    // SAFETY: the call writes at most as many bytes as the buffer has, and says how many pids it wrote.
    let n = unsafe { libc::proc_listchildpids(pid, all.as_mut_ptr().cast(), (all.len() * size_of::<i32>()) as i32) };
    all.truncate(n.max(0) as usize);
    all
}

pub fn usage(pid: i32) -> (f64, f64) {
    unsafe extern "C" {
        /// How many ns a tick of the CPU times is, as a fraction.
        fn mach_timebase_info(out: *mut [u32; 2]) -> i32;
    }
    // SAFETY: both are plain data, filled by calls that write one of each.
    unsafe {
        let mut r: libc::rusage_info_v2 = std::mem::zeroed();
        let mut t = [0u32; 2];
        libc::proc_pid_rusage(pid, libc::RUSAGE_INFO_V2, (&raw mut r).cast());
        mach_timebase_info(&mut t);
        let ns = (r.ri_user_time + r.ri_system_time) as f64 * t[0] as f64 / t[1] as f64;
        (ns / 1e9, r.ri_phys_footprint as f64 / (1 << 20) as f64)
    }
}

pub fn work(pid: i32) -> [f64; 2] {
    // SAFETY: plain data, filled by a call that writes one of it.
    unsafe {
        let mut r: libc::rusage_info_v4 = std::mem::zeroed();
        libc::proc_pid_rusage(pid, libc::RUSAGE_INFO_V4, (&raw mut r).cast());
        [r.ri_instructions as f64, (r.ri_pkg_idle_wkups + r.ri_interrupt_wkups) as f64]
    }
}

/// Lets the program's side of a pty be opened, 0 if that went well.
pub fn unlock(m: &File) -> i32 {
    // SAFETY: two ioctls on the pty master.
    unsafe { libc::ioctl(m.as_raw_fd(), libc::TIOCPTYGRANT as _) | libc::ioctl(m.as_raw_fd(), libc::TIOCPTYUNLK as _) }
}

pub fn device(m: &File) -> io::Result<String> {
    let mut name = [0u8; 128];
    // SAFETY: writes at most 128 bytes.
    if unsafe { libc::ioctl(m.as_raw_fd(), libc::TIOCPTYGNAME as _, name.as_mut_ptr()) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(CStr::from_bytes_until_nul(&name).unwrap_or_default().to_string_lossy().into_owned())
}
