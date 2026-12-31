// Who tells the daemon to stop. When an app ends, macOS (loginwindow) sends SIGTERM to every program that was started from
// inside it, so quitting Ghostty reaches ph and each agent in it. Then ph comes back by itself (core/again.rs). Anybody else
// who sends it, as a person or a script, means ph: it stops. So does loginwindow while the Mac logs out or shuts down.
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int, c_void};
use std::sync::atomic::{AtomicI32, Ordering};

const LOGINWINDOW: &str = "/System/Library/CoreServices/loginwindow.app/Contents/MacOS/loginwindow";
/// What loginwindow posts goes on after this: the names are in its binary.
const POSTS: &str = "com.apple.system.loginwindow.";

unsafe extern "C" {
    fn notify_register_check(name: *const c_char, token: *mut c_int) -> u32;
    fn notify_check(token: c_int, check: *mut c_int) -> u32;
    fn proc_pidpath(pid: c_int, buffer: *mut c_void, size: u32) -> c_int;
}

/// The pid that sent the last SIGTERM, -1 for none.
static FROM: AtomicI32 = AtomicI32::new(-1);

extern "C" fn told(_: c_int, info: *mut libc::siginfo_t, _: *mut c_void) {
    // SAFETY: with SA_SIGINFO the kernel passes a valid siginfo_t.
    FROM.store(unsafe { (*info).si_pid }, Ordering::SeqCst);
}

/// Whether the Mac is about to log out, restart or shut down: ph asks only when it is told to stop, which wakes nobody before.
pub struct Leaving {
    begun: Vec<c_int>,
    off: Option<c_int>,
}

impl Leaving {
    pub fn watch() -> Leaving {
        let posts = std::env::var("PH_LOGOUT").unwrap_or(POSTS.into());
        let token = |name: &str| {
            let (name, mut t) = (CString::new(format!("{posts}{name}")).ok()?, 0);
            // SAFETY: a NUL-terminated name and a valid out-pointer.
            let ok = unsafe { notify_register_check(name.as_ptr(), &mut t) } == 0;
            ok.then(|| {
                posted(t); // the first look always says yes
                t
            })
        };
        Leaving { begun: ["logoutInitiated", "restartinitiated", "shutdownInitiated"].into_iter().filter_map(token).collect(), off: token("logoutcancelled") }
    }

    /// Begun since the last look, and not called off.
    fn now(&self) -> bool {
        let begun = self.begun.iter().filter(|t| posted(**t)).count() > 0;
        !self.off.is_some_and(posted) && begun
    }
}

fn posted(token: c_int) -> bool {
    let mut yes = 0;
    // SAFETY: a token that notify_register_check gave, and a valid out-pointer.
    unsafe { notify_check(token, &mut yes) == 0 && yes != 0 }
}

/// Take SIGTERM with a handler, since sigwait does not say who sent it. It stays blocked in every thread but the one that is in `wait`.
pub fn listen() {
    // SAFETY: sigaction is plain data, and the handler only stores to an atomic.
    unsafe {
        let mut a: libc::sigaction = std::mem::zeroed();
        a.sa_sigaction = told as *const () as libc::sighandler_t;
        a.sa_flags = libc::SA_SIGINFO;
        libc::sigaction(libc::SIGTERM, &a, std::ptr::null_mut());
    }
}

/// Wait for the next SIGTERM. True if it came because the app ended that ph was started from.
pub fn wait(blocked: &libc::sigset_t, leaving: &Leaving) -> bool {
    let mut but = *blocked;
    // SAFETY: a sigset_t we own; sigsuspend returns after a handler ran, and no signal is lost between the look and the wait.
    unsafe { libc::sigdelset(&mut but, libc::SIGTERM) };
    loop {
        let from = FROM.swap(-1, Ordering::SeqCst);
        if from >= 0 {
            let who = program(from);
            let app = !who.is_empty() && who == std::env::var("PH_LOGINWINDOW").unwrap_or(LOGINWINDOW.into());
            let leaves = leaving.now();
            eprintln!("ph: signal 15 from pid {from}, {}{}", if who.is_empty() { "which is gone" } else { &who }, if app && !leaves { "" } else if app { ": the Mac logs out, stopping" } else { ", stopping" });
            return app && !leaves;
        }
        // SAFETY: as above.
        unsafe { libc::sigsuspend(&but) };
    }
}

/// The file of a program that runs, also of another user. Empty if it is gone: then nobody knows who it was.
fn program(pid: i32) -> String {
    #[cfg(feature = "forks")]
    if let Some(f) = crate::proc::forked(pid) {
        return f.0;
    }
    let mut buf = [0u8; 4096];
    // SAFETY: proc_pidpath writes at most the given size, and ends it with a NUL.
    let n = unsafe { proc_pidpath(pid, buf.as_mut_ptr().cast(), buf.len() as u32) };
    if n > 0 { CStr::from_bytes_until_nul(&buf).map(|s| s.to_string_lossy().into_owned()).unwrap_or_default() } else { String::new() }
}
