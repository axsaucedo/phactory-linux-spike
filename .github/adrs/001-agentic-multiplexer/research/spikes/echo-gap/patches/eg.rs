// Trial switches of the echo-gap spike, read from PH_EG: conn, sock, pty,
// tty, ttyout (only the drawing), chrome, part, qos, and rt for real-time scheduling of every thread on a
// key's way or rt-client, rt-conn, rt-core, rt-reader for one. Joined by `+` and
// compared whole: "part" has "rt" in it, which once spoiled an hour of numbers.
// Not for merging.
use std::os::fd::RawFd;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{SendError, Sender};

pub fn on(what: &str) -> bool {
    static S: OnceLock<String> = OnceLock::new();
    S.get_or_init(|| std::env::var("PH_EG").unwrap_or_default()).split('+').any(|s| s == what)
}

/// The core waits in poll() instead of on its channel.
pub fn polls() -> bool {
    on("sock") || on("pty") || on("tty")
}

static ASLEEP: AtomicBool = AtomicBool::new(false);
static PIPE: OnceLock<[RawFd; 2]> = OnceLock::new();

fn pipe() -> [RawFd; 2] {
    *PIPE.get_or_init(|| {
        let mut p = [0; 2];
        // SAFETY: pipe fills two descriptors.
        unsafe {
            libc::pipe(p.as_mut_ptr());
            for fd in p {
                libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC);
                libc::fcntl(fd, libc::F_SETFL, libc::O_NONBLOCK);
            }
        }
        p
    })
}

pub fn asleep(yes: bool) {
    ASLEEP.store(yes, Ordering::SeqCst);
}

/// Wait until one of these can be read, or a message was sent. Which can.
pub fn wait(fds: &[RawFd], ms: i32) -> Vec<bool> {
    let mut p: Vec<libc::pollfd> = std::iter::once(&pipe()[0]).chain(fds).map(|&fd| libc::pollfd { fd, events: libc::POLLIN, revents: 0 }).collect();
    // SAFETY: valid pollfds.
    unsafe { libc::poll(p.as_mut_ptr(), p.len() as _, ms) };
    asleep(false);
    if p[0].revents != 0 {
        let mut b = [0u8; 64];
        // SAFETY: into a local buffer; the pipe does not block.
        unsafe { libc::read(p[0].fd, b.as_mut_ptr().cast(), b.len()) };
    }
    p[1..].iter().map(|p| p.revents != 0).collect()
}

pub fn readable(fd: RawFd) -> bool {
    let mut p = libc::pollfd { fd, events: libc::POLLIN, revents: 0 };
    // SAFETY: one valid pollfd.
    unsafe { libc::poll(&mut p, 1, 0) == 1 }
}

/// Sends to the core and wakes it up where it waits.
pub struct Tx<T>(pub Sender<T>);

impl<T> Clone for Tx<T> {
    fn clone(&self) -> Self {
        Tx(self.0.clone())
    }
}

impl<T> Tx<T> {
    pub fn send(&self, m: T) -> Result<(), SendError<T>> {
        self.0.send(m)?;
        if polls() && ASLEEP.swap(false, Ordering::SeqCst) {
            // SAFETY: one byte into our pipe, which does not block.
            unsafe { libc::write(pipe()[1], [0u8].as_ptr().cast(), 1) };
        }
        Ok(())
    }
}

/// A higher scheduling class for the thread that calls it.
pub fn boost(who: &str) {
    if on("qos") {
        // SAFETY: only about the calling thread.
        unsafe { libc::pthread_set_qos_class_self_np(libc::qos_class_t::QOS_CLASS_USER_INTERACTIVE, 0) };
    }
    if on("rt") || on(&format!("rt-{who}")) {
        unsafe extern "C" {
            fn mach_thread_self() -> u32;
            fn thread_policy_set(t: u32, flavor: u32, info: *const u32, n: u32) -> i32;
        }
        // THREAD_TIME_CONSTRAINT_POLICY, in ticks of 1/24 us: no period, 0.5 ms
        // of work, done within 1 ms, may be interrupted.
        let p = [0u32, 12_000, 24_000, 1];
        // SAFETY: four words as the policy has them.
        let r = unsafe { thread_policy_set(mach_thread_self(), 2, p.as_ptr(), 4) };
        if r != 0 {
            eprintln!("ph: thread_policy_set: {r}");
        }
    }
}
