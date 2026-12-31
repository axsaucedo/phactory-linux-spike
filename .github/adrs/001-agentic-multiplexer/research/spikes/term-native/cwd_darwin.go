package main

/*
#include <libproc.h>
#include <sys/proc_info.h>
#include <string.h>
#include <unistd.h>
static int cwdof(int pid, char *buf, int n) {
	struct proc_vnodepathinfo v;
	if (proc_pidinfo(pid, PROC_PIDVNODEPATHINFO, 0, &v, sizeof(v)) <= 0) return -1;
	strlcpy(buf, v.pvi_cdir.vip_path, n);
	return 0;
}
*/
import "C"
import "unsafe"

// cwdOf returns a process's current folder (macOS libproc), or "".
func cwdOf(pid int) string {
	var buf [1024]C.char
	if C.cwdof(C.int(pid), &buf[0], 1024) != 0 {
		return ""
	}
	return C.GoString((*C.char)(unsafe.Pointer(&buf[0])))
}

// ttyName returns the name of the terminal on stdin, e.g. /dev/ttys012.
func ttyName() string {
	p := C.ttyname(0)
	if p == nil {
		return ""
	}
	return C.GoString(p)
}
