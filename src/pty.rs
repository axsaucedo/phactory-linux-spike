// Pane programs: start on a new pty as a session leader, resize, signal, reap.
// Straight on libc. Looking at what a process is doing is in proc.rs.
use std::fs::File;
use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::OnceLock;

pub struct Spawned {
    pub master: OwnedFd,
    pub pid: i32,
}

/// With a cell in pixels, 0 if nobody knows: a program that draws pictures may ask here, and
/// macOS tells it of a change of any of the four, so also of larger letters.
fn winsize(cols: u16, rows: u16, cell: (u32, u32)) -> libc::winsize {
    let px = |n: u16, c: u32| (n as u32).saturating_mul(c).min(u16::MAX as u32) as u16;
    libc::winsize { ws_row: rows, ws_col: cols, ws_xpixel: px(cols, cell.0), ws_ypixel: px(rows, cell.1) }
}

/// The open-file limit the daemon was started with, which is what its panes'
/// programs get.
static FILE_LIMIT: OnceLock<libc::rlimit> = OnceLock::new();
/// Three per pane and one or two per client. More than this macOS refuses
/// where the hard limit says "unlimited".
const MAX_FILES: libc::rlim_t = 10240;

/// macOS starts programs with 256 open files, enough for about 80 panes.
pub fn raise_file_limit() {
    let mut l = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
    // SAFETY: getrlimit fills a struct we own and setrlimit reads one.
    unsafe {
        if libc::getrlimit(libc::RLIMIT_NOFILE, &mut l) != 0 || l.rlim_cur >= MAX_FILES {
            return;
        }
        let _ = FILE_LIMIT.set(l);
        l.rlim_cur = MAX_FILES.min(l.rlim_max);
        if libc::setrlimit(libc::RLIMIT_NOFILE, &l) != 0 {
            eprintln!("ph: cannot raise the open-file limit: {}", io::Error::last_os_error());
        }
    }
}

/// The daemon blocks its stop signals for its signal thread, and may itself
/// have been started with some ignored (by nohup, or a script's `&`). A program
/// inherits both, and so does all that it starts, and then Ctrl-C, a hangup or
/// a plain kill never reaches it. One that runs a person's command starts with neither.
pub fn take_signals(cmd: &mut Command) {
    // SAFETY: the closure only calls async-signal-safe functions (sigprocmask, signal).
    unsafe {
        cmd.pre_exec(|| {
            let mut none: libc::sigset_t = std::mem::zeroed();
            libc::sigemptyset(&mut none);
            libc::sigprocmask(libc::SIG_SETMASK, &none, std::ptr::null_mut());
            for sig in 1..32 {
                libc::signal(sig, libc::SIG_DFL); // KILL and STOP refuse, harmlessly
            }
            Ok(())
        });
    }
}

pub fn spawn(argv: &[String], cwd: &str, env: &[(&str, String)], cols: u16, rows: u16) -> io::Result<Spawned> {
    if argv.is_empty() || argv[0].is_empty() {
        return Err(io::Error::other("empty argv"));
    }
    let (mut m, mut s): (RawFd, RawFd) = (-1, -1);
    let mut ws = winsize(cols.max(1), rows.max(1), (0, 0));
    // SAFETY: openpty writes two fds into the out-parameters; name and termios may be null.
    if unsafe { libc::openpty(&mut m, &mut s, std::ptr::null_mut(), std::ptr::null_mut(), &mut ws) } != 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: both fds were just returned by openpty and are owned by nobody else.
    let (master, slave) = unsafe { (OwnedFd::from_raw_fd(m), File::from_raw_fd(s)) };
    // SAFETY: plain fcntl on an fd we own.
    unsafe { libc::fcntl(master.as_raw_fd(), libc::F_SETFD, libc::FD_CLOEXEC) };
    let mut cmd = Command::new(&argv[0]);
    cmd.args(&argv[1..]);
    if !cwd.is_empty() {
        cmd.current_dir(cwd);
    }
    // Never let a pane believe it runs inside a tmux, nor that it is the session from which ph was restarted.
    for k in ["TMUX", "TMUX_PANE", "PH_STARTED_BY", "PH_LEVEL", "PH_AUTO_NAME"] {
        cmd.env_remove(k);
    }
    cmd.env("TERM", "xterm-256color");
    for (k, v) in env {
        cmd.env(k, v);
    }
    cmd.stdin(Stdio::from(slave.try_clone()?)).stdout(Stdio::from(slave.try_clone()?)).stderr(Stdio::from(slave));
    let files = FILE_LIMIT.get().copied();
    take_signals(&mut cmd);
    // SAFETY: the closure only calls async-signal-safe functions (setrlimit, setsid, ioctl).
    unsafe {
        cmd.pre_exec(move || {
            if let Some(l) = &files {
                libc::setrlimit(libc::RLIMIT_NOFILE, l);
            }
            // New session, and the pty (now fd 0) as its controlling terminal.
            if libc::setsid() < 0 || libc::ioctl(0, libc::TIOCSCTTY as _, 0) < 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let child = cmd.spawn()?;
    // The Child handle is dropped without waiting: the core reaps.
    Ok(Spawned { master, pid: child.id() as i32 })
}

pub fn resize(fd: RawFd, cols: u16, rows: u16, cell: (u32, u32)) {
    let ws = winsize(cols.max(1), rows.max(1), cell);
    // SAFETY: TIOCSWINSZ reads a winsize; fd is a pty master owned by the caller.
    unsafe { libc::ioctl(fd, libc::TIOCSWINSZ, &ws) };
}

/// Write one byte, if the pty takes it without waiting. A pty that polls as
/// writable has room for one byte and promises no more.
pub fn write_byte(fd: RawFd, b: u8) -> bool {
    let mut p = libc::pollfd { fd, events: libc::POLLOUT, revents: 0 };
    // SAFETY: one valid pollfd and no wait; the write reads one byte we own.
    unsafe { libc::poll(&mut p, 1, 0) == 1 && p.revents == libc::POLLOUT && libc::write(fd, (&raw const b).cast(), 1) == 1 }
}

/// Signal a pane program's whole process group (it is a session leader, so
/// its pgid is its pid).
pub fn kill_group(pid: i32, sig: i32) {
    if pid > 0 {
        // SAFETY: kill(2) with a negative pid signals a process group; no memory involved.
        unsafe { libc::kill(-pid, sig) };
    }
}

/// Whether anything is left in that process group.
pub fn group_lives(pid: i32) -> bool {
    // SAFETY: kill(2) with signal 0 only asks.
    pid > 0 && unsafe { libc::kill(-pid, 0) } == 0
}

/// Reap one program that has ended, if any: its pid, and "N" for exit code N
/// or "sigN" for a signal.
pub fn reap() -> Option<(i32, String)> {
    let mut status = 0;
    // SAFETY: waitpid with a valid out-pointer. The daemon's only children
    // are its panes' programs and `ph index`, which no pane is found for.
    let pid = unsafe { libc::waitpid(-1, &mut status, libc::WNOHANG) };
    let how = if libc::WIFEXITED(status) {
        libc::WEXITSTATUS(status).to_string()
    } else if libc::WIFSIGNALED(status) {
        format!("sig{}", libc::WTERMSIG(status))
    } else {
        "?".into()
    };
    (pid > 0).then_some((pid, how))
}

/// A signal in the words a shell uses for it ("Killed: 9").
pub fn signal_name(sig: i32) -> String {
    // SAFETY: strsignal returns a NUL-terminated string for any number; it is
    // copied at once, and only the core thread calls this.
    unsafe { std::ffi::CStr::from_ptr(libc::strsignal(sig)) }.to_string_lossy().into_owned()
}

/// How many bytes wait there that the program has not read, if it reads key by key as an agent does.
pub fn unread(master: RawFd) -> i32 {
    let mut n = 0;
    // A Mac's master tells what waits for the other side. On Linux it tells what waits for us, so the other side is asked itself.
    // SAFETY: TIOCGPTPEER opens the other side of a pty master we own, as an fd that is ours to close; FIONREAD writes one int.
    #[cfg(target_os = "linux")]
    unsafe {
        let side = libc::ioctl(master, libc::TIOCGPTPEER, libc::O_RDONLY | libc::O_NOCTTY | libc::O_NONBLOCK | libc::O_CLOEXEC);
        if side >= 0 {
            libc::ioctl(side, libc::FIONREAD, &mut n);
            libc::close(side);
        }
    }
    // SAFETY: as above.
    #[cfg(not(target_os = "linux"))]
    unsafe {
        libc::ioctl(master, libc::FIONREAD, &mut n)
    };
    n
}

/// The process group in front on a pane's pty (the program the owner is
/// talking to: a shell, or what the shell started), or None.
pub fn foreground(master: RawFd) -> Option<i32> {
    // SAFETY: tcgetpgrp on a pty master we own.
    let pg = unsafe { libc::tcgetpgrp(master) };
    (pg > 0).then_some(pg)
}
