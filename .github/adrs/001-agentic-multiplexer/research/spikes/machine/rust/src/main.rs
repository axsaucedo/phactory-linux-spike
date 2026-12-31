// Same protocol as the Go version, std only. LIST | NEW n | TYPE id text | DUMP id | STATS | QUIT (ATTACH omitted for brevity: DUMP covers reads)
use std::collections::HashMap;
use std::ffi::CStr;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::fd::{FromRawFd, RawFd};
use std::os::raw::{c_char, c_int, c_ulong};
use std::os::unix::net::{UnixListener, UnixStream};
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

extern "C" {
    fn posix_openpt(flags: c_int) -> c_int;
    fn grantpt(fd: c_int) -> c_int;
    fn unlockpt(fd: c_int) -> c_int;
    fn ptsname(fd: c_int) -> *const c_char;
    fn setsid() -> c_int;
    fn ioctl(fd: c_int, req: c_ulong, ...) -> c_int;
}
const O_RDWR: c_int = 2;
const O_NOCTTY: c_int = 0x20000;
const TIOCSCTTY: c_ulong = 0x20007461;

struct Pty { shell_pid: u32, master: File, buf: Arc<Mutex<(Vec<u8>, u64)>> }
type Ptys = Arc<Mutex<HashMap<u32, Pty>>>;

fn log(f: &Arc<Mutex<File>>, s: String) {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    let _ = writeln!(f.lock().unwrap(), "{} {}", t, s);
}

fn spawn(ptys: &Ptys, next: &Arc<Mutex<u32>>) -> std::io::Result<u32> {
    unsafe {
        let m = posix_openpt(O_RDWR | O_NOCTTY);
        if m < 0 || grantpt(m) < 0 || unlockpt(m) < 0 { return Err(std::io::Error::last_os_error()); }
        let name = CStr::from_ptr(ptsname(m)).to_str().unwrap().to_string();
        let slave = OpenOptions::new().read(true).write(true).open(&name)?;
        let sh = std::env::var("SHELL").unwrap_or("/bin/zsh".into());
        let mut cmd = Command::new(sh);
        cmd.arg("-i").env("TERM", "xterm-256color")
            .stdin(Stdio::from(slave.try_clone()?)).stdout(Stdio::from(slave.try_clone()?)).stderr(Stdio::from(slave));
        cmd.pre_exec(|| { setsid(); ioctl(0, TIOCSCTTY, 0); Ok(()) });
        let child = cmd.spawn()?;
        let master = File::from_raw_fd(m as RawFd);
        let mut rd = master.try_clone()?;
        let buf = Arc::new(Mutex::new((Vec::new(), 0u64)));
        let b2 = buf.clone();
        std::thread::spawn(move || {
            let mut b = vec![0u8; 65536];
            while let Ok(n) = rd.read(&mut b) {
                if n == 0 { break; }
                let mut g = b2.lock().unwrap();
                g.1 += n as u64; g.0.extend_from_slice(&b[..n]);
                let l = g.0.len(); if l > 262144 { g.0.drain(..l - 262144); }
            }
        });
        let mut nx = next.lock().unwrap(); let id = *nx; *nx += 1;
        let pid = child.id();
        std::thread::spawn(move || { let mut c = child; let _ = c.wait(); });
        ptys.lock().unwrap().insert(id, Pty { shell_pid: pid, master, buf });
        Ok(id)
    }
}

fn handle(s: UnixStream, ptys: Ptys, next: Arc<Mutex<u32>>, lf: Arc<Mutex<File>>, start: Instant) {
    let mut w = s.try_clone().unwrap();
    for line in BufReader::new(s).lines() {
        let line = match line { Ok(l) => l, Err(_) => return };
        let f: Vec<&str> = line.splitn(3, ' ').collect();
        match f[0] {
            "LIST" => { for (id, p) in ptys.lock().unwrap().iter() { let _ = writeln!(w, "{} pid={} bytes={}", id, p.shell_pid, p.buf.lock().unwrap().1); } let _ = writeln!(w, "OK"); }
            "NEW" => { let n: u32 = f.get(1).and_then(|x| x.parse().ok()).unwrap_or(1);
                for _ in 0..n { match spawn(&ptys, &next) { Ok(id) => { let _ = writeln!(w, "{}", id); } Err(e) => { let _ = writeln!(w, "ERR {}", e); break; } } }
                let _ = writeln!(w, "OK"); }
            "TYPE" if f.len() == 3 => { let id: u32 = f[1].parse().unwrap_or(0);
                match ptys.lock().unwrap().get_mut(&id) { Some(p) => { let _ = p.master.write_all(format!("{}\r", f[2]).as_bytes()); let _ = writeln!(w, "OK"); } None => { let _ = writeln!(w, "ERR nopty"); } } }
            "DUMP" => { let id: u32 = f.get(1).and_then(|x| x.parse().ok()).unwrap_or(0);
                if let Some(p) = ptys.lock().unwrap().get(&id) { let g = p.buf.lock().unwrap(); let _ = w.write_all(&g.0); let _ = writeln!(w, "\nOK total={}", g.1); } else { let _ = writeln!(w, "ERR nopty"); } }
            "STATS" => { let g = ptys.lock().unwrap(); let tot: u64 = g.values().map(|p| p.buf.lock().unwrap().1).sum();
                let _ = writeln!(w, "pid={} uptime={}s ptys={} bytes_read={}", std::process::id(), start.elapsed().as_secs(), g.len(), tot); }
            "QUIT" => { let _ = writeln!(w, "OK bye"); log(&lf, "QUIT".into()); std::process::exit(0); }
            _ => { let _ = writeln!(w, "ERR unknown"); }
        }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let arg = |k: &str, d: &str| a.iter().position(|x| x == k).map(|i| a[i + 1].clone()).unwrap_or(d.into());
    let sock = arg("-sock", "./tmp/rust.sock");
    if a[1] == "client" {
        let req = a.iter().skip(2).filter(|x| *x != "-sock" && **x != sock).cloned().collect::<Vec<_>>().join(" ");
        let mut s = UnixStream::connect(&sock).expect("connect");
        writeln!(s, "{}", req).unwrap();
        s.set_read_timeout(Some(Duration::from_secs(30))).unwrap();
        for l in BufReader::new(s).lines() { let l = match l { Ok(l) => l, Err(_) => break }; println!("{}", l); if l.starts_with("OK") || l.starts_with("ERR") || req == "STATS" { break; } }
        return;
    }
    let logp = arg("-log", "./tmp/rust.log");
    if std::env::var("PTYSPIKE_CHILD").is_err() {
        let lf = OpenOptions::new().create(true).append(true).open(&logp).unwrap();
        let mut c = Command::new(&a[0]);
        c.args(&a[1..]).env("PTYSPIKE_CHILD", "1").stdin(Stdio::null()).stdout(lf.try_clone().unwrap()).stderr(lf);
        unsafe { c.pre_exec(|| { setsid(); Ok(()) }); }
        let ch = c.spawn().unwrap(); println!("daemon pid {}", ch.id()); return;
    }
    let lf = Arc::new(Mutex::new(OpenOptions::new().create(true).append(true).open(&logp).unwrap()));
    let _ = std::fs::remove_file(&sock);
    let l = UnixListener::bind(&sock).unwrap();
    let ptys: Ptys = Arc::new(Mutex::new(HashMap::new())); let next = Arc::new(Mutex::new(1u32)); let start = Instant::now();
    log(&lf, format!("START pid={} ppid={} rust", std::process::id(), unsafe { getppid() }));
    for _ in 0..arg("-shells", "1").parse::<u32>().unwrap() { let _ = spawn(&ptys, &next); }
    let tick: u64 = arg("-tick", "0").parse().unwrap();
    { let (p, lf, st) = (ptys.clone(), lf.clone(), start); std::thread::spawn(move || loop { std::thread::sleep(Duration::from_secs(60));
        let g = p.lock().unwrap(); log(&lf, format!("HEARTBEAT pid={} uptime={}s ptys={}", std::process::id(), st.elapsed().as_secs(), g.len())); }); }
    if tick > 0 { let cmd = arg("-tickcmd", "echo tick"); let (p, lf) = (ptys.clone(), lf.clone());
        std::thread::spawn(move || loop { std::thread::sleep(Duration::from_secs(tick));
            let mut g = p.lock().unwrap(); for q in g.values_mut() { let _ = q.master.write_all(format!("{}\r", cmd).as_bytes()); } log(&lf, format!("TICK typed into {} ptys", g.len())); }); }
    for s in l.incoming().flatten() { let (p, n, lf) = (ptys.clone(), next.clone(), lf.clone()); std::thread::spawn(move || handle(s, p, n, lf, start)); }
}
extern "C" { fn getppid() -> c_int; }
