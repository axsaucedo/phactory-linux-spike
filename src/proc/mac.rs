// How macOS is asked about processes and about itself, for proc.rs: by libc, and by iostat for how busy it is.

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

pub fn began(pid: i32) -> Option<std::time::SystemTime> {
    start_time(pid).map(|t| std::time::UNIX_EPOCH + std::time::Duration::from_micros(t))
}

pub fn parent(pid: i32) -> i32 {
    // SAFETY: proc_bsdshortinfo is plain data; proc_pidinfo fills at most `size` bytes of it.
    let mut info: libc::proc_bsdshortinfo = unsafe { std::mem::zeroed() };
    let size = std::mem::size_of::<libc::proc_bsdshortinfo>() as i32;
    // SAFETY: valid pointer and size for PROC_PIDT_SHORTBSDINFO.
    let n = unsafe { libc::proc_pidinfo(pid, libc::PROC_PIDT_SHORTBSDINFO, 0, (&mut info as *mut libc::proc_bsdshortinfo).cast(), size) };
    if n == size { info.pbsi_ppid as i32 } else { 0 }
}

pub fn tty(pid: i32) -> Option<u32> {
    // SAFETY: proc_bsdinfo is plain data; proc_pidinfo fills at most `size` bytes of it.
    let mut info: libc::proc_bsdinfo = unsafe { std::mem::zeroed() };
    let size = std::mem::size_of::<libc::proc_bsdinfo>() as i32;
    // SAFETY: valid pointer and size for PROC_PIDTBSDINFO.
    let n = unsafe { libc::proc_pidinfo(pid, libc::PROC_PIDTBSDINFO, 0, (&mut info as *mut libc::proc_bsdinfo).cast(), size) };
    (n == size).then_some(info.e_tdev)
}

pub fn input(pid: i32) -> Option<u32> {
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

pub fn path(pid: i32) -> String {
    let mut buf = [0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
    // SAFETY: proc_pidpath writes at most the given size into buf.
    let n = unsafe { libc::proc_pidpath(pid, buf.as_mut_ptr().cast(), buf.len() as u32) };
    String::from_utf8_lossy(&buf[..n.max(0) as usize]).into_owned()
}

pub fn name(pid: i32) -> String {
    let mut buf = [0u8; 256];
    // SAFETY: proc_name writes at most the given size into buf.
    let n = unsafe { libc::proc_name(pid, buf.as_mut_ptr().cast(), buf.len() as u32) };
    String::from_utf8_lossy(&buf[..n.max(0) as usize]).into_owned()
}

pub fn group(pgid: i32) -> Vec<i32> {
    const PROC_PGRP_ONLY: u32 = 2; // sys/proc_info.h; not in the libc crate
    listed(PROC_PGRP_ONLY, pgid)
}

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

pub fn args_env(pid: i32) -> (usize, Vec<String>) {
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

pub fn idle() -> Option<u64> {
    // Its first line is since the start of the Mac, its last one the two seconds: user, system, idle and three loads.
    let o = std::process::Command::new("/usr/sbin/iostat").args(["-n", "0", "-c", "2", "-w", "2"]).output().ok()?;
    String::from_utf8_lossy(&o.stdout).lines().last()?.split_whitespace().nth(2)?.parse().ok()
}

pub fn pressure() -> Option<u64> {
    let (mut level, mut len) = (0i32, std::mem::size_of::<i32>());
    // SAFETY: sysctlbyname writes at most len bytes into level, which has that many.
    let r = unsafe { libc::sysctlbyname(c"kern.memorystatus_vm_pressure_level".as_ptr(), (&mut level as *mut i32).cast(), &mut len, std::ptr::null_mut(), 0) };
    (r == 0).then_some(level as u64)
}
