//! ph, phfake and the runner in one program, for the checks while one works. macOS looks at every program that is started, which takes
//! 20 to 130 ms on a busy Mac, and a run of all workflows starts some 10,000. A fork of a program that runs already takes 2 ms. So
//! where one of ours would be started, the child stays what it is after the fork and becomes that program: a process of its own as ever,
//! with its own pid, terminal, signals and environment. The workflows, the runner and ph's own code are the same as in `make test-all`.
//!
//! What a start does and a fork does not is done here: signals, open files, the arguments. What stays another way: macOS says of such a
//! process that it is this program, so each writes down who it is, and ph asks there (`forked` in src/proc.rs, only with the feature
//! `forks`). And whatever a shell in a workflow starts is a real start of the same program under its name.
use std::ffi::{CStr, CString, c_char, c_int};
use std::os::unix::ffi::OsStrExt;
use std::sync::atomic::{AtomicU8, Ordering};

unsafe extern "C" {
    fn _NSGetArgv() -> *mut *mut *mut c_char;
    fn _NSGetArgc() -> *mut c_int;
    fn _NSGetEnviron() -> *mut *mut *mut c_char;
    fn execvP(file: *const c_char, path: *const c_char, argv: *const *const c_char) -> c_int;
}

const RUNNER: u8 = 1;
const PH: u8 = 2;
const FAKE: u8 = 4;
/// All that this process has been, also before its forks. The code of a program that has run here has left things behind, a lock that is held for example, so nobody becomes
/// the same once more: such a one is really started, as the runner of each workflow is.
static AM: AtomicU8 = AtomicU8::new(0);

const FAKES: [&str; 8] = ["phfake", "claude", "claude.exe", "codex", "copilot", "nvim", "ghostty", "caffeinate"];

/// Which of the three a file is, by its name: they are links to this very program.
fn which(file: &str) -> Option<u8> {
    // Workflows make copies and links with names of their own: ph-dev, phfake-terminal, or page for a link to ph.
    let of = |f: &str| match f.rsplit('/').next().unwrap_or("") {
        "runner" => Some(RUNNER),
        n if n.starts_with("phfake") || FAKES.contains(&n) => Some(FAKE),
        n if n == "ph" || n.starts_with("ph-") => Some(PH),
        _ => None,
    };
    of(file).or_else(|| of(&std::fs::read_link(file).ok()?.to_string_lossy()))
}

/// The file that a name without a folder stands for, as a start looks for it.
fn found(name: &str) -> String {
    let of = |d: &std::path::Path| Some(d.join(name)).filter(|f| f.is_file()).map(|f| f.to_string_lossy().into_owned());
    if name.contains('/') { name.into() } else { std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).find_map(|d| of(&d)).unwrap_or(name.into()) }
}

/// What a program gets that asks for its own file (Rust's current_exe). The three are one file with several names, and macOS says any of
/// them, or the one before a fork: so it is the name that this process was started with.
///
/// # Safety
/// As that of dyld: `size` is that of `buf`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _NSGetExecutablePath(buf: *mut c_char, size: *mut u32) -> c_int {
    // SAFETY: the caller's promise, and the arguments of this process.
    unsafe {
        let me = found(&CStr::from_ptr(**_NSGetArgv()).to_string_lossy());
        let room = *size as usize;
        *size = me.len() as u32 + 1;
        if room <= me.len() {
            return -1;
        }
        std::ptr::copy_nonoverlapping(me.as_ptr().cast(), buf, me.len());
        *buf.add(me.len()) = 0;
        0
    }
}

/// Writes down for ph who this process is now. Also after a real start: the three are one file with several names, and macOS says any of them.
fn who(own: &str, path: &str, args: &[&[u8]]) {
    let mut say = Vec::from(path.as_bytes());
    say.push(0);
    say.extend(args.len().to_string().bytes());
    args.iter().for_each(|w| { say.push(0); say.extend_from_slice(w) });
    // SAFETY: the environment as it is now. No other thread of this process is there yet.
    unsafe {
        let mut env = *_NSGetEnviron();
        while !env.is_null() && !(*env).is_null() {
            say.push(0);
            say.extend_from_slice(CStr::from_ptr(*env).to_bytes());
            env = env.add(1);
        }
    }
    let to = format!("{own}forks/{}", std::process::id());
    let _ = std::fs::write(format!("{to}.new"), &say).and_then(|_| std::fs::rename(format!("{to}.new"), &to));
}

fn become_it(what: u8) -> ! {
    AM.fetch_or(what, Ordering::SeqCst);
    let done = std::panic::catch_unwind(|| match what {
        PH => ph::main(),
        FAKE => phfake::main(),
        _ => runner::main(),
    });
    std::process::exit(if done.is_ok() { 0 } else { 101 })
}

/// Rust's Command calls this in the child after the fork, when all else is done for it: folder, terminal, environment, input and output.
///
/// # Safety
/// As that of libc: C strings, and a list that ends with null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn execvp(file: *const c_char, argv: *const *const c_char) -> c_int {
    // SAFETY: the caller's promise. This runs in a child with one thread, which nobody shares.
    unsafe {
        let all: Vec<&CStr> = (0..).map(|i| *argv.add(i)).take_while(|p| !p.is_null()).map(|p| CStr::from_ptr(p)).collect();
        let path = found(&CStr::from_ptr(file).to_string_lossy());
        let own = std::env::var("FAST_LINKS").unwrap_or_default();
        let what = which(&path).filter(|w| !own.is_empty() && path.starts_with(&own) && AM.load(Ordering::SeqCst) & w == 0 && std::env::var_os("FAST_REAL").is_none());
        let Some(what) = what else {
            let search = std::env::var_os("PATH").and_then(|p| CString::new(p.as_bytes()).ok()).unwrap_or_default();
            // It is no fork of ours from here on: ph asks macOS who it is, or finds what one of ours writes down as it starts.
            let me = format!("{own}forks/{}", std::process::id());
            let was = std::fs::read(&me).ok().filter(|_| !own.is_empty() && std::fs::remove_file(&me).is_ok());
            let no = execvP(file, search.as_ptr(), argv);
            let why = std::io::Error::last_os_error().raw_os_error().unwrap_or(0);
            if let Some(was) = was {
                let _ = std::fs::write(&me, was);
            }
            *libc::__error() = why;
            return no;
        };
        // Before the parent hears that it is there.
        who(&own, &path, &all.iter().map(|a| a.to_bytes()).collect::<Vec<_>>());
        // A start gives back every signal that is not ignored, and Rust's own start ignores SIGPIPE.
        for sig in 1..32 {
            let mut now: libc::sigaction = std::mem::zeroed();
            if libc::sigaction(sig, std::ptr::null(), &mut now) == 0 && now.sa_sigaction != libc::SIG_IGN {
                libc::signal(sig, libc::SIG_DFL);
            }
        }
        libc::signal(libc::SIGPIPE, libc::SIG_IGN);
        let args: Vec<*mut c_char> = all.iter().map(|a| CString::from(*a).into_raw()).chain([std::ptr::null_mut()]).collect();
        *_NSGetArgc() = all.len() as c_int;
        *_NSGetArgv() = Vec::leak(args).as_mut_ptr();
        // And it closes what is marked so. One of these tells the parent that the child is there.
        for fd in 3..libc::getdtablesize().min(4096) {
            let f = libc::fcntl(fd, libc::F_GETFD);
            if f != -1 && f & libc::FD_CLOEXEC != 0 {
                libc::close(fd);
            }
        }
        // Rust's thread that forked waits with a semaphore of its parent, which macOS does not allow here (signal 5). A new thread makes its
        // own. This one hears no signal any more, since ph waits for its signals with threads that it knows.
        let mut all: libc::sigset_t = std::mem::zeroed();
        libc::sigfillset(&mut all);
        let mut none: libc::sigset_t = std::mem::zeroed();
        libc::sigemptyset(&mut none);
        libc::pthread_sigmask(libc::SIG_SETMASK, &all, std::ptr::null_mut());
        let go = std::thread::Builder::new().stack_size(8 << 20).spawn(move || {
            libc::pthread_sigmask(libc::SIG_SETMASK, &none, std::ptr::null_mut());
            become_it(what)
        });
        match go {
            Ok(_) => loop {
                libc::pause();
            },
            Err(_) => libc::_exit(127),
        }
    }
}

fn main() {
    // One that counts its lines (make fast-map) and has no word of where to, as the ph that a window starts with an environment of its
    // own, would leave a file of counts in the folder that it is in: this one, or the home folder.
    #[cfg(counts)]
    if std::env::var_os("LLVM_PROFILE_FILE").is_none() {
        unsafe extern "C" {
            fn __llvm_profile_set_filename(name: *const c_char);
        }
        // SAFETY: a C string that is never freed. Nothing is written before the end of this process.
        unsafe { __llvm_profile_set_filename(c"/dev/null".as_ptr()) };
    }
    let me = std::env::current_exe().unwrap_or_default().to_string_lossy().into_owned();
    if let Ok(own) = std::env::var("FAST_LINKS") {
        let all: Vec<Vec<u8>> = std::env::args_os().map(|a| a.as_bytes().to_vec()).collect();
        who(&own, &me, &all.iter().map(|a| a.as_slice()).collect::<Vec<_>>());
    }
    // Never a guess: a workflow that ran a stand-in where ph was meant had passed. `make fast` is red if there is such a line.
    let Some(what) = which(&me) else {
        let file = std::env::var("FAST_WRONG").unwrap_or("wrong".into());
        let _ = std::fs::OpenOptions::new().create(true).append(true).open(file).and_then(|mut f| std::io::Write::write_all(&mut f, format!("{me} in {}\n", std::env::current_dir().unwrap_or_default().display()).as_bytes()));
        eprintln!("fast: {me} is neither ph, the runner nor a stand-in by its name");
        std::process::exit(97);
    };
    become_it(what)
}
