// Zig 0.15 port, libc via @cImport. Protocol subset: NEW n | TYPE id text | DUMP id | STATS | QUIT. Single-threaded poll loop.
const std = @import("std");
const c = @cImport({
    @cInclude("stdlib.h");
    @cInclude("fcntl.h");
    @cInclude("unistd.h");
    @cInclude("poll.h");
    @cInclude("sys/ioctl.h");
    @cInclude("sys/socket.h");
    @cInclude("sys/un.h");
    @cInclude("signal.h");
    @cInclude("time.h");
});

const MAXP = 64;
const BUFMAX = 262144;
var pfd: [MAXP]c_int = undefined; // master fds
var ppid: [MAXP]c_int = undefined;
var ptotal: [MAXP]u64 = [_]u64{0} ** MAXP;
var pbuf: [MAXP][BUFMAX]u8 = undefined;
var plen: [MAXP]usize = [_]usize{0} ** MAXP;
var np: usize = 0;
var logfd: c_int = -1;

fn logf(comptime fmt: []const u8, args: anytype) void {
    var b: [512]u8 = undefined;
    const s = std.fmt.bufPrint(&b, "{d} " ++ fmt ++ "\n", .{@as(i64, c.time(null))} ++ args) catch return;
    _ = c.write(logfd, s.ptr, s.len);
}

fn spawn() !void {
    if (np >= MAXP) return error.Full;
    const m = c.posix_openpt(c.O_RDWR | c.O_NOCTTY);
    if (m < 0 or c.grantpt(m) < 0 or c.unlockpt(m) < 0) return error.Pty;
    const name = c.ptsname(m);
    const pid = c.fork();
    if (pid == 0) {
        _ = c.setsid();
        const s = c.open(name, c.O_RDWR);
        _ = c.ioctl(s, c.TIOCSCTTY, @as(c_int, 0));
        _ = c.dup2(s, 0);
        _ = c.dup2(s, 1);
        _ = c.dup2(s, 2);
        _ = c.setenv("TERM", "xterm-256color", 1);
        const sh = c.getenv("SHELL");
        const shell: [*c]const u8 = if (sh != null) sh else "/bin/zsh";
        _ = c.execl(shell, shell, "-i", @as([*c]const u8, null));
        c._exit(127);
    }
    _ = c.fcntl(m, c.F_SETFL, c.O_NONBLOCK);
    pfd[np] = m;
    ppid[np] = pid;
    np += 1;
}

pub fn main() !void {
    const a = std.heap.page_allocator;
    const args = try std.process.argsAlloc(a);
    var sock: []const u8 = "tmp/zig.sock";
    var logp: []const u8 = "tmp/zig.log";
    var shells: usize = 1;
    var client_req: ?[]const u8 = null;
    var i: usize = 1;
    var is_client = false;
    while (i < args.len) : (i += 1) {
        if (std.mem.eql(u8, args[i], "-sock")) {
            i += 1;
            sock = args[i];
        } else if (std.mem.eql(u8, args[i], "-log")) {
            i += 1;
            logp = args[i];
        } else if (std.mem.eql(u8, args[i], "-shells")) {
            i += 1;
            shells = try std.fmt.parseInt(usize, args[i], 10);
        } else if (std.mem.eql(u8, args[i], "client")) {
            is_client = true;
        } else if (is_client) {
            client_req = try std.mem.join(a, " ", args[i..]);
            break;
        }
    }
    var addr: c.sockaddr_un = std.mem.zeroes(c.sockaddr_un);
    addr.sun_family = c.AF_UNIX;
    @memcpy(addr.sun_path[0..sock.len], sock);
    const s = c.socket(c.AF_UNIX, c.SOCK_STREAM, 0);
    if (is_client) {
        if (c.connect(s, @ptrCast(&addr), @sizeOf(c.sockaddr_un)) != 0) return error.Connect;
        const req = try std.fmt.allocPrint(a, "{s}\n", .{client_req.?});
        _ = c.write(s, req.ptr, req.len);
        var b: [65536]u8 = undefined;
        var tv = c.timeval{ .tv_sec = 5, .tv_usec = 0 };
        _ = c.setsockopt(s, c.SOL_SOCKET, c.SO_RCVTIMEO, &tv, @sizeOf(c.timeval));
        while (true) {
            const n = c.read(s, &b, b.len);
            if (n <= 0) break;
            _ = c.write(1, &b, @intCast(n));
            if (std.mem.indexOf(u8, b[0..@intCast(n)], "OK") != null or std.mem.indexOf(u8, b[0..@intCast(n)], "pid=") != null) break;
        }
        return;
    }
    // daemonise: fork, parent exits
    const logz = try a.dupeZ(u8, logp);
    logfd = c.open(logz, c.O_CREAT | c.O_WRONLY | c.O_APPEND, @as(c_int, 0o644));
    const f = c.fork();
    if (f > 0) {
        std.debug.print("daemon pid {d}\n", .{f});
        return;
    }
    _ = c.setsid();
    std.posix.sigaction(std.posix.SIG.PIPE, &.{ .handler = .{ .handler = std.posix.SIG.IGN }, .mask = std.posix.sigemptyset(), .flags = 0 }, null);
    _ = c.unlink(try a.dupeZ(u8, sock));
    if (c.bind(s, @ptrCast(&addr), @sizeOf(c.sockaddr_un)) != 0 or c.listen(s, 16) != 0) return error.Bind;
    logf("START pid={d} ppid={d} zig", .{ c.getpid(), c.getppid() });
    var k: usize = 0;
    while (k < shells) : (k += 1) try spawn();
    const start = c.time(null);
    var lastbeat = start;
    while (true) {
        var fds: [MAXP + 1]c.pollfd = undefined;
        fds[0] = .{ .fd = s, .events = c.POLLIN, .revents = 0 };
        for (0..np) |j| fds[j + 1] = .{ .fd = pfd[j], .events = c.POLLIN, .revents = 0 };
        _ = c.poll(&fds, @intCast(np + 1), 1000);
        for (0..np) |j| {
            if (fds[j + 1].revents & c.POLLIN != 0) {
                var tmp: [65536]u8 = undefined;
                const n = c.read(pfd[j], &tmp, tmp.len);
                if (n > 0) {
                    const nn: usize = @intCast(n);
                    ptotal[j] += nn;
                    if (plen[j] + nn > BUFMAX) {
                        const drop = plen[j] + nn - BUFMAX;
                        std.mem.copyForwards(u8, pbuf[j][0 .. plen[j] - drop], pbuf[j][drop..plen[j]]);
                        plen[j] -= drop;
                    }
                    @memcpy(pbuf[j][plen[j] .. plen[j] + nn], tmp[0..nn]);
                    plen[j] += nn;
                }
            }
        }
        if (c.time(null) - lastbeat >= 60) {
            lastbeat = c.time(null);
            logf("HEARTBEAT pid={d} uptime={d}s ptys={d}", .{ c.getpid(), lastbeat - start, np });
        }
        if (fds[0].revents & c.POLLIN != 0) {
            const cl = c.accept(s, null, null);
            var rb: [4096]u8 = undefined;
            const n = c.read(cl, &rb, rb.len);
            if (n > 0) {
                const line = std.mem.trimRight(u8, rb[0..@intCast(n)], "\r\n");
                var out: [256]u8 = undefined;
                if (std.mem.startsWith(u8, line, "NEW")) {
                    const cnt = std.fmt.parseInt(usize, std.mem.trim(u8, line[3..], " "), 10) catch 1;
                    var q: usize = 0;
                    while (q < cnt) : (q += 1) spawn() catch break;
                    _ = c.write(cl, "OK\n", 3);
                } else if (std.mem.startsWith(u8, line, "TYPE ")) {
                    var it = std.mem.splitScalar(u8, line[5..], ' ');
                    const id = std.fmt.parseInt(usize, it.next().?, 10) catch 0;
                    const text = line[5 + (it.index orelse 0) ..];
                    if (id >= 1 and id <= np) {
                        _ = c.write(pfd[id - 1], text.ptr, text.len);
                        _ = c.write(pfd[id - 1], "\r", 1);
                    }
                    _ = c.write(cl, "OK\n", 3);
                } else if (std.mem.startsWith(u8, line, "DUMP ")) {
                    const id = std.fmt.parseInt(usize, line[5..], 10) catch 0;
                    if (id >= 1 and id <= np) _ = c.write(cl, &pbuf[id - 1], plen[id - 1]);
                    _ = c.write(cl, "\nOK\n", 4);
                } else if (std.mem.startsWith(u8, line, "STATS")) {
                    var tot: u64 = 0;
                    for (0..np) |j| tot += ptotal[j];
                    const m = std.fmt.bufPrint(&out, "pid={d} uptime={d}s ptys={d} bytes_read={d}\n", .{ c.getpid(), c.time(null) - start, np, tot }) catch "";
                    _ = c.write(cl, m.ptr, m.len);
                } else if (std.mem.startsWith(u8, line, "QUIT")) {
                    _ = c.write(cl, "OK bye\n", 7);
                    logf("QUIT", .{});
                    return;
                }
            }
            _ = c.close(cl);
        }
    }
}
