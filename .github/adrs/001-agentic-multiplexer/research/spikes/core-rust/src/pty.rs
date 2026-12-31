// Pseudo-terminal spawn and resize, straight on libc.
use std::fs::File;
use std::io;
use std::os::fd::{FromRawFd, RawFd};
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};

pub struct Spawned {
    pub master: File,
    pub child: Child,
}

fn winsize(cols: u16, rows: u16) -> libc::winsize {
    libc::winsize { ws_row: rows, ws_col: cols, ws_xpixel: 0, ws_ypixel: 0 }
}

pub fn spawn(argv: &[String], cwd: &str, env: &[(String, String)], cols: u16, rows: u16) -> io::Result<Spawned> {
    let (mut m, mut s): (RawFd, RawFd) = (0, 0);
    let mut ws = winsize(cols, rows);
    if unsafe { libc::openpty(&mut m, &mut s, std::ptr::null_mut(), std::ptr::null_mut(), &mut ws) } != 0 {
        return Err(io::Error::last_os_error());
    }
    unsafe { libc::fcntl(m, libc::F_SETFD, libc::FD_CLOEXEC) };
    let slave = unsafe { File::from_raw_fd(s) };
    let mut cmd = Command::new(&argv[0]);
    cmd.args(&argv[1..]).current_dir(cwd);
    // Never inherit the outer multiplexer: shell rc files and Claude hooks may key on these.
    for k in ["TMUX", "TMUX_PANE", "TERM_PROGRAM", "TERM_PROGRAM_VERSION", "ITERM_SESSION_ID", "LC_TERMINAL", "LC_TERMINAL_VERSION"] {
        cmd.env_remove(k);
    }
    cmd.env("TERM", "xterm-256color").env("COLORTERM", "truecolor");
    for (k, v) in env {
        cmd.env(k, v);
    }
    cmd.stdin(Stdio::from(slave.try_clone()?)).stdout(Stdio::from(slave.try_clone()?)).stderr(Stdio::from(slave));
    unsafe {
        cmd.pre_exec(|| {
            // New session, and make the pty (now fd 0) our controlling terminal.
            if libc::setsid() < 0 || libc::ioctl(0, libc::TIOCSCTTY as _, 0) < 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let child = cmd.spawn()?;
    Ok(Spawned { master: unsafe { File::from_raw_fd(m) }, child })
}

pub fn resize(fd: RawFd, cols: u16, rows: u16) {
    let ws = winsize(cols, rows);
    unsafe { libc::ioctl(fd, libc::TIOCSWINSZ, &ws) };
}

pub fn term_size(fd: RawFd) -> (u16, u16) {
    let mut ws = winsize(0, 0);
    if unsafe { libc::ioctl(fd, libc::TIOCGWINSZ, &mut ws) } != 0 || ws.ws_col == 0 {
        return (80, 24);
    }
    (ws.ws_col, ws.ws_row)
}

/// Put fd 0 in raw mode; returns the old settings for restore().
pub fn raw_mode() -> libc::termios {
    unsafe {
        let mut t: libc::termios = std::mem::zeroed();
        libc::tcgetattr(0, &mut t);
        let old = t;
        libc::cfmakeraw(&mut t);
        libc::tcsetattr(0, libc::TCSANOW, &t);
        old
    }
}

pub fn restore(t: &libc::termios) {
    unsafe { libc::tcsetattr(0, libc::TCSANOW, t) };
}
