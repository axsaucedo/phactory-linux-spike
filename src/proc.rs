// Looking at processes: name, folder, command line, start time, the members of
// a group; at what powers the machine, and how busy it is. Straight on libc and read-only; starting, signalling and reaping a
// pane's program is in pty.rs.

use std::io::Read;
use std::os::fd::AsRawFd;
use std::process::{Command, Stdio};
use std::time::Duration;

/// Start time of a process in microseconds since the epoch, or None if it
/// does not exist. Used to recognise our own orphans after a crash without
/// trusting a pid that may have been reused.
pub fn start_time(pid: i32) -> Option<u64> {
    if pid <= 0 {
        return None;
    }
    // SAFETY: proc_bsdinfo is plain data; proc_pidinfo fills at most `size` bytes of it.
    let mut info: libc::proc_bsdinfo = unsafe { std::mem::zeroed() };
    let size = std::mem::size_of::<libc::proc_bsdinfo>() as i32;
    // SAFETY: valid pointer and size for PROC_PIDTBSDINFO.
    let n = unsafe { libc::proc_pidinfo(pid, libc::PROC_PIDTBSDINFO, 0, (&mut info as *mut libc::proc_bsdinfo).cast(), size) };
    if n != size {
        return None;
    }
    Some(info.pbi_start_tvsec * 1_000_000 + info.pbi_start_tvusec)
}

/// The parent of a process, also of one of root's, as `login` is.
pub fn parent(pid: i32) -> i32 {
    // SAFETY: proc_bsdshortinfo is plain data; proc_pidinfo fills at most `size` bytes of it.
    let mut info: libc::proc_bsdshortinfo = unsafe { std::mem::zeroed() };
    let size = std::mem::size_of::<libc::proc_bsdshortinfo>() as i32;
    // SAFETY: valid pointer and size for PROC_PIDT_SHORTBSDINFO.
    let n = unsafe { libc::proc_pidinfo(pid, libc::PROC_PIDT_SHORTBSDINFO, 0, (&mut info as *mut libc::proc_bsdshortinfo).cast(), size) };
    if n == size { info.pbsi_ppid as i32 } else { 0 }
}

/// The terminal device that a process belongs to, if it may be asked: not one of root's.
fn tty(pid: i32) -> Option<u32> {
    // SAFETY: proc_bsdinfo is plain data; proc_pidinfo fills at most `size` bytes of it.
    let mut info: libc::proc_bsdinfo = unsafe { std::mem::zeroed() };
    let size = std::mem::size_of::<libc::proc_bsdinfo>() as i32;
    // SAFETY: valid pointer and size for PROC_PIDTBSDINFO.
    let n = unsafe { libc::proc_pidinfo(pid, libc::PROC_PIDTBSDINFO, 0, (&mut info as *mut libc::proc_bsdinfo).cast(), size) };
    (n == size).then_some(info.e_tdev)
}

/// The terminal device that a process reads its input from, if that is one.
fn input(pid: i32) -> Option<u32> {
    /// `struct vnode_fdinfo` of <sys/proc_info.h>: what is said of the open file, and then of what it opens.
    #[repr(C)]
    struct Fd {
        file: [u64; 3],
        vnode: libc::vnode_info,
    }
    const PROC_PIDFDVNODEINFO: i32 = 1;
    // SAFETY: plain data, of which proc_pidfdinfo fills at most `size` bytes.
    let mut info: Fd = unsafe { std::mem::zeroed() };
    let size = std::mem::size_of::<Fd>() as i32;
    // SAFETY: valid pointer and size for that flavour.
    let n = unsafe { libc::proc_pidfdinfo(pid, 0, PROC_PIDFDVNODEINFO, (&mut info as *mut Fd).cast(), size) };
    (n == size).then_some(info.vnode.vi_stat.vst_rdev)
}

/// Only in the program for quick checks (tools/fast), where one of the test's programs is a fork and no start, so macOS does not know who
/// it is: its file, and its arguments and environment as `args_env` gives them.
#[cfg(feature = "forks")]
pub fn forked(pid: i32) -> Option<(String, (usize, Vec<String>))> {
    let file = format!("{}forks/{pid}", std::env::var("FAST_LINKS").ok()?);
    let since = std::fs::metadata(&file).ok()?.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?;
    // Written by an earlier process with this number.
    if (since.as_micros() as u64) < start_time(pid)? {
        return None;
    }
    let b = std::fs::read(file).ok()?;
    let mut w = b.split(|c| *c == 0).map(|s| String::from_utf8_lossy(s).into_owned());
    let (path, argc) = (w.next()?, w.next()?.parse().ok()?);
    Some((path, (argc, w.collect())))
}

/// The file a process was started from.
fn path(pid: i32) -> String {
    #[cfg(feature = "forks")]
    if let Some(f) = forked(pid) {
        return f.0;
    }
    let mut buf = [0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
    // SAFETY: proc_pidpath writes at most the given size into buf.
    let n = unsafe { libc::proc_pidpath(pid, buf.as_mut_ptr().cast(), buf.len() as u32) };
    String::from_utf8_lossy(&buf[..n.max(0) as usize]).into_owned()
}

/// The ph of the host user, by the folder of its socket or of its layout, heeds none of the four variables with which a test puts its own program in the place of a
/// terminal app, of codesign or of a plugin that comes with ph: it may have been started by a program that has them. Before any thread is there.
pub fn real(files: &[&str]) {
    let own: Vec<_> = files.iter().filter_map(|f| std::fs::canonicalize(std::path::Path::new(f).parent()?).ok()).collect();
    let homes = [home(), std::env::var("HOME").ok()];
    if homes.iter().flatten().any(|h| [".ph", ".ph-dev"].iter().any(|d| std::fs::canonicalize(format!("{h}/{d}")).is_ok_and(|f| own.contains(&f)))) {
        for v in ["PH_TERMINAL", "PH_TERMINAL_LIKE", "PH_CODESIGN", "PH_SHIPPED"] {
            // SAFETY: no other thread is there yet.
            unsafe { std::env::remove_var(v) };
        }
    }
}

/// The home folder that macOS has for this user, whatever HOME says.
fn home() -> Option<String> {
    // SAFETY: getpwuid gives a pointer that is good until the next call, or null, and no other thread is there yet.
    unsafe {
        let p = libc::getpwuid(libc::getuid());
        (!p.is_null()).then(|| std::ffi::CStr::from_ptr((*p).pw_dir).to_string_lossy().into_owned())
    }
}

/// The program that the tests type with, which stands for a terminal app: PH_TERMINAL has its path.
pub fn test_terminal(pid: i32) -> bool {
    std::env::var("PH_TERMINAL").is_ok_and(|t| !t.is_empty() && t == path(pid))
}

/// The terminal apps: what the path of the program has in it, so that no others are looked at further, the name that it is signed
/// with, and the team that signs it. Without a team it is anyone whom Apple has made a developer. Apple itself signs its own.
const TERMINALS: [(&str, &str, &str); 7] = [
    ("/Ghostty.app/", "com.mitchellh.ghostty", "24VZTF6M5V"),
    ("/iTerm.app/", "com.googlecode.iterm2", "H7V7XYVQ7D"),
    ("/Terminal.app/", "com.apple.Terminal", "Apple"),
    ("/kitty.app/", "net.kovidgoyal.kitty", ""),
    ("/WezTerm.app/", "com.github.wez.wezterm", ""),
    ("/Warp.app/", "dev.warp.Warp-Stable", ""),
    ("/Alacritty.app/", "org.alacritty", ""),
];

/// In place of a pid: the window is one that iTerm2 keeps in a server of its own. Any program can start that server and have it open
/// a terminal, so the server says nothing of who types.
pub const SERVER: i32 = -1;

/// Whether a program is that server, by its name. The tests have one with a name of its own.
fn server(path: &str) -> bool {
    let test = std::env::var("PH_TERMINAL_LIKE").is_ok_and(|t| !t.is_empty() && path.ends_with(&format!("{t}-server")));
    path.rsplit('/').next().is_some_and(|n| n.starts_with("iTermServer")) || test
}

/// How long macOS may take to say who signed a program: on a busy Mac seconds.
const SAYS: Duration = Duration::from_secs(20);

/// The terminal app that a program calls itself by its path, which proves nothing yet. The tests have one with a name of its own.
fn terminal_app(path: &str) -> Option<&'static (&'static str, &'static str, &'static str)> {
    let test = std::env::var("PH_TERMINAL_LIKE").is_ok_and(|t| !t.is_empty() && path.ends_with(&t));
    TERMINALS.iter().find(|t| path.contains(t.0)).or(test.then_some(&TERMINALS[0]))
}

/// Whether the program that runs as `at` is that terminal app, by who signed it. Its path says nothing, since any program can choose
/// one, and the folder of the app is not asked: with an icon of one's own on it that is no more as it was signed, and the program is.
/// macOS's own codesign looks at the running process. None if it could not say.
pub fn signed(at: i32) -> Option<bool> {
    let began = start_time(at)?;
    let (_, name, team) = terminal_app(&path(at))?;
    let by = match *team {
        "Apple" => "anchor apple".into(),
        "" => "anchor apple generic and certificate leaf[field.1.2.840.113635.100.6.1.13] exists".into(),
        team => format!("anchor apple generic and certificate leaf[subject.OU] = \"{team}\""),
    };
    let codesign = std::env::var("PH_CODESIGN").unwrap_or("/usr/bin/codesign".into());
    // Its result comes as a word in its output, and not as that of a child: the daemon collects all of those that end (pty::reap).
    let (of, pid) = (format!("={by} and identifier \"{name}\""), at.to_string());
    let mut c = Command::new("/bin/sh").args(["-c", r#""$@" > /dev/null 2>&1; echo $?"#, "sh", &codesign, "--verify", "-R", &of, &pid]).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let mut said = c.stdout.take()?;
    let mut fd = libc::pollfd { fd: said.as_raw_fd(), events: libc::POLLIN, revents: 0 };
    // SAFETY: one pollfd of ours, for as long as macOS may take.
    if unsafe { libc::poll(&mut fd, 1, SAYS.as_millis() as i32) } <= 0 {
        let _ = c.kill(); // it has not ended, so the number is still its own
        return None;
    }
    let mut code = String::new();
    said.read_to_string(&mut code).ok()?;
    // 3 is codesign's word for a program that is signed by somebody else, or by nobody it knows. And still the same process, not
    // another one that has its number now.
    match code.trim() {
        _ if start_time(at) != Some(began) => Some(false),
        "0" => Some(true),
        "3" => Some(false),
        _ => None,
    }
}

/// The program that a client's window belongs to, by its parents, if it calls itself a terminal app (`signed` says whether it is) and
/// the client is in that window itself: reading from its own terminal and not from a pipe, not below a pane of `daemon`, not left by a parent that has gone, and not on a terminal that a
/// program in between made (script, tmux), which could type there.
pub fn window(client: i32, daemon: i32) -> Option<i32> {
    let at = tty(client);
    if at.is_none() || input(client) != at {
        return None;
    }
    let mut pid = client;
    for _ in 0..100 {
        if pid <= 1 || pid == daemon {
            return None;
        }
        if server(&path(pid)) {
            return Some(SERVER);
        }
        if test_terminal(pid) || terminal_app(&path(pid)).is_some() {
            return (pid != client).then_some(pid);
        }
        if tty(pid).is_some_and(|t| Some(t) != at) {
            return None;
        }
        pid = parent(pid);
    }
    None
}

/// A process and those above it, the nearest first, up to this one or launchd, and then the
/// first process of the session that the last of them is in: that one's id stays also after a
/// parent on the way has ended.
pub fn line(pid: i32) -> Vec<i32> {
    let me = std::process::id() as i32;
    let mut all: Vec<i32> = std::iter::successors(Some(pid), |p| Some(parent(*p))).take_while(|p| *p > 1 && *p != me).take(64).collect();
    // SAFETY: getsid only asks, and says -1 of a process that is gone.
    all.extend(all.last().map(|p| unsafe { libc::getsid(*p) }));
    all
}

/// The program that shows the terminal we run in: what started the first
/// process of our session, which is often `login` with the shell under it. In a
/// pane that is ph and in tmux it is tmux, never the terminal further out.
pub fn terminal() -> i32 {
    // SAFETY: getsid of ourselves.
    parent(unsafe { libc::getsid(0) })
}

/// A process's short name ("zsh", "claude", "nvim").
pub fn name(pid: i32) -> String {
    #[cfg(feature = "forks")]
    if let Some(f) = forked(pid) {
        return f.0.rsplit('/').next().unwrap_or_default().into();
    }
    let mut buf = [0u8; 256];
    // SAFETY: proc_name writes at most the given size into buf.
    let n = unsafe { libc::proc_name(pid, buf.as_mut_ptr().cast(), buf.len() as u32) };
    String::from_utf8_lossy(&buf[..n.max(0) as usize]).into_owned()
}

/// Every process in a process group: the whole foreground job, not only its
/// leader, so Neovim started by a notes app or an agent behind a wrapper
/// still counts.
pub fn group(pgid: i32) -> Vec<i32> {
    const PROC_PGRP_ONLY: u32 = 2; // sys/proc_info.h; not in the libc crate
    listed(PROC_PGRP_ONLY, pgid)
}

/// The processes that a process started and that still run.
pub fn children(pid: i32) -> Vec<i32> {
    const PROC_PPID_ONLY: u32 = 6; // sys/proc_info.h; not in the libc crate
    listed(PROC_PPID_ONLY, pid)
}

fn listed(kind: u32, of: i32) -> Vec<i32> {
    let mut buf = vec![0i32; 256];
    // SAFETY: proc_listpids writes at most buffersize bytes of pids into buf.
    let n = unsafe { libc::proc_listpids(kind, of as u32, buf.as_mut_ptr().cast(), (buf.len() * 4) as i32) };
    buf.truncate((n.max(0) / 4) as usize);
    buf.retain(|p| *p > 0);
    buf
}

/// A process's whole command line, arguments joined by spaces, or empty.
pub fn args(pid: i32) -> String {
    argv(pid).join(" ")
}

/// The same, word by word.
pub fn argv(pid: i32) -> Vec<String> {
    let (argc, mut all) = args_env(pid);
    all.truncate(argc);
    all
}

/// A variable in the environment a process was started with.
pub fn env(pid: i32, name: &str) -> Option<String> {
    let (argc, all) = args_env(pid);
    all.iter().skip(argc).find_map(|v| v.strip_prefix(name)?.strip_prefix('=')).filter(|v| !v.is_empty()).map(String::from)
}

/// A process's arguments and, after that many strings, its environment.
fn args_env(pid: i32) -> (usize, Vec<String>) {
    #[cfg(feature = "forks")]
    if let Some(f) = forked(pid) {
        return f.1;
    }
    let mut mib = [libc::CTL_KERN, libc::KERN_PROCARGS2, pid];
    let mut buf = vec![0u8; 256 << 10];
    let mut len = buf.len();
    // SAFETY: sysctl writes at most len bytes into buf and the length back into len.
    let r = unsafe { libc::sysctl(mib.as_mut_ptr(), 3, buf.as_mut_ptr().cast(), &mut len, std::ptr::null_mut(), 0) };
    if r != 0 || len < 4 {
        return (0, Vec::new());
    }
    // argc, the executable path, padding NULs, then argc NUL-ended arguments
    // and the environment. An argument can be empty and still counts.
    let argc = i32::from_ne_bytes([buf[0], buf[1], buf[2], buf[3]]) as usize;
    let b = &buf[4..len];
    let path = b.iter().position(|c| *c == 0).unwrap_or(b.len());
    let first = b[path..].iter().position(|c| *c != 0).map_or(b.len(), |i| path + i);
    (argc, b[first..].split(|c| *c == 0).map(|s| String::from_utf8_lossy(s).into_owned()).collect())
}

/// The folder a process is in now.
pub fn cwd(pid: i32) -> Option<String> {
    // SAFETY: proc_vnodepathinfo is plain data; proc_pidinfo fills at most `size` bytes.
    let mut info: libc::proc_vnodepathinfo = unsafe { std::mem::zeroed() };
    let size = std::mem::size_of::<libc::proc_vnodepathinfo>() as i32;
    // SAFETY: valid pointer and size for PROC_PIDVNODEPATHINFO.
    let n = unsafe { libc::proc_pidinfo(pid, libc::PROC_PIDVNODEPATHINFO, 0, (&mut info as *mut libc::proc_vnodepathinfo).cast(), size) };
    if n != size {
        return None;
    }
    let p = &info.pvi_cdir.vip_path;
    // SAFETY: the kernel writes a NUL-terminated path into this fixed array.
    let s = unsafe { std::ffi::CStr::from_ptr(p.as_ptr().cast()) };
    Some(s.to_string_lossy().into_owned()).filter(|s| !s.is_empty())
}

/// The files that a process has open, by their paths.
pub fn open_files(pid: i32) -> Vec<String> {
    // sys/proc_info.h; not in the libc crate
    const PROC_PIDFDVNODEPATHINFO: i32 = 2;
    #[repr(C)]
    struct Open {
        _file: [u64; 3], // struct proc_fileinfo
        at: libc::vnode_info_path,
    }
    let size = std::mem::size_of::<libc::proc_fdinfo>();
    // SAFETY: without a buffer it only says how many bytes it would write.
    let n = unsafe { libc::proc_pidinfo(pid, libc::PROC_PIDLISTFDS, 0, std::ptr::null_mut(), 0) };
    let mut fds = vec![libc::proc_fdinfo { proc_fd: 0, proc_fdtype: 0 }; n.max(0) as usize / size + 16];
    // SAFETY: it writes at most the length of fds in bytes.
    let n = unsafe { libc::proc_pidinfo(pid, libc::PROC_PIDLISTFDS, 0, fds.as_mut_ptr().cast(), (fds.len() * size) as i32) };
    fds.truncate(n.max(0) as usize / size);
    let path = |fd: &libc::proc_fdinfo| {
        // SAFETY: Open is plain data; proc_pidfdinfo fills at most `size` bytes of it.
        let mut info: Open = unsafe { std::mem::zeroed() };
        let size = std::mem::size_of::<Open>() as i32;
        // SAFETY: valid pointer and size for PROC_PIDFDVNODEPATHINFO.
        let n = unsafe { libc::proc_pidfdinfo(pid, fd.proc_fd, PROC_PIDFDVNODEPATHINFO, (&mut info as *mut Open).cast(), size) };
        // SAFETY: the kernel writes a NUL-terminated path into this fixed array.
        (n == size).then(|| unsafe { std::ffi::CStr::from_ptr(info.at.vip_path.as_ptr().cast()) }.to_string_lossy().into_owned())
    };
    fds.iter().filter(|f| f.proc_fdtype == libc::PROX_FDTYPE_VNODE as u32).filter_map(path).collect()
}

/// Whether the machine runs on mains power, if it can be told. One without a
/// battery always does. PH_POWER_FILE names a file that says `mains` or `battery`
/// instead, for the tests; there no file is a machine that cannot tell.
pub fn mains() -> Option<bool> {
    if let Some(f) = std::env::var_os("PH_POWER_FILE") {
        return std::fs::read_to_string(f).ok().map(|t| t.trim() == "mains");
    }
    // Loaded here and not linked: linked, it costs every ph command a
    // millisecond at its start, and only the daemon ever asks.
    // SAFETY: the function takes nothing and returns a number: seconds, -1
    // while the battery's time is not known yet, -2 for a source without an end.
    unsafe {
        let kit = libc::dlopen(c"/System/Library/Frameworks/IOKit.framework/IOKit".as_ptr(), libc::RTLD_LAZY);
        let ask = if kit.is_null() { kit } else { libc::dlsym(kit, c"IOPSGetTimeRemainingEstimate".as_ptr()) };
        (!ask.is_null()).then(|| std::mem::transmute::<*mut libc::c_void, extern "C" fn() -> f64>(ask)() == -2.0)
    }
}

/// Whether macOS still knows who we are. After a sign-out it does not: what goes on running
/// then has a number and no name, and no program in it can log in anywhere. This can take
/// its time. PH_LOGIN_FILE names a file that says `gone` instead, for the tests.
pub fn login() -> bool {
    if let Some(f) = std::env::var_os("PH_LOGIN_FILE") {
        return std::fs::read_to_string(f).map_or(true, |t| t.trim() != "gone");
    }
    // SAFETY: only asked whether there is an answer; nothing is read from it.
    unsafe { !libc::getpwuid(libc::getuid()).is_null() }
}

/// For the tests PH_LOAD_FILE names a file with what the Mac would say: the load, and after it how much of the processor is idle and
/// the level of the memory, where a test needs them. What is not there is what a machine cannot tell. None without that variable.
fn told(n: usize) -> Option<Option<f64>> {
    let f = std::env::var_os("PH_LOAD_FILE")?;
    Some(std::fs::read_to_string(f).ok().and_then(|t| t.split_whitespace().nth(n)?.parse().ok()))
}

/// How much of the processor is idle, in percent, over the next two seconds.
pub fn idle() -> Option<u64> {
    if let Some(told) = told(1) {
        return told.map(|n| n as u64);
    }
    // Its first line is since the start of the Mac, its last one the two seconds: user, system, idle and three loads.
    let o = std::process::Command::new("/usr/sbin/iostat").args(["-n", "0", "-c", "2", "-w", "2"]).output().ok()?;
    String::from_utf8_lossy(&o.stdout).lines().last()?.split_whitespace().nth(2)?.parse().ok()
}

/// What macOS says of its memory: 1 is well, 2 a warning, 4 critical.
pub fn pressure() -> Option<u64> {
    if let Some(told) = told(2) {
        return told.map(|n| n as u64);
    }
    let (mut level, mut len) = (0i32, std::mem::size_of::<i32>());
    // SAFETY: sysctlbyname writes at most len bytes into level, which has that many.
    let r = unsafe { libc::sysctlbyname(c"kern.memorystatus_vm_pressure_level".as_ptr(), (&mut level as *mut i32).cast(), &mut len, std::ptr::null_mut(), 0) };
    (r == 0).then_some(level as u64)
}

/// The load of the last minute, if it can be told.
pub fn load() -> Option<f64> {
    if let Some(told) = told(0) {
        return told;
    }
    let mut load = 0.0;
    // SAFETY: getloadavg writes as many numbers as it is asked for, here one.
    (unsafe { libc::getloadavg(&mut load, 1) } == 1).then_some(load)
}
