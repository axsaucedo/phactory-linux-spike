// Probe: one window, one full-libghostty surface (Metal renderer, the owner's
// Ghostty config) showing a pane of the amux daemon. Two ways:
//   PROBE_MODE=exec  the surface runs `amux attach <id>` (a relay, stock Ghostty behaviour)
//   PROBE_MODE=host  host-managed IO: Swift speaks the daemon socket and feeds bytes in
// Not product code: keys are passed in the simplest way, no IME, no clipboard.
import AppKit
import libghostty

let env = ProcessInfo.processInfo.environment
let amuxBin = env["AMUX_BIN"]!
let sock = env["AMUX_SOCK"]!
let paneId = Int(env["PROBE_PANE"] ?? "1")!
let mode = env["PROBE_MODE"] ?? "exec"
let out = env["PROBE_OUT"]

func log(_ s: String) { FileHandle.standardError.write((s + "\n").data(using: .utf8)!) }

// MARK: - the daemon socket (host mode): 1 type byte, 4-byte length, payload

final class DaemonConn {
    let fd: Int32
    init?(path: String) {
        fd = socket(AF_UNIX, SOCK_STREAM, 0)
        var a = sockaddr_un()
        a.sun_family = sa_family_t(AF_UNIX)
        withUnsafeMutableBytes(of: &a.sun_path) { p in _ = path.utf8CString.withUnsafeBytes { memcpy(p.baseAddress, $0.baseAddress, min($0.count, p.count)) } }
        let ok = withUnsafePointer(to: &a) { $0.withMemoryRebound(to: sockaddr.self, capacity: 1) { connect(fd, $0, socklen_t(MemoryLayout<sockaddr_un>.size)) } }
        if ok != 0 { return nil }
    }
    func send(_ t: UInt8, _ p: [UInt8]) {
        var h: [UInt8] = [t, UInt8(p.count >> 24 & 255), UInt8(p.count >> 16 & 255), UInt8(p.count >> 8 & 255), UInt8(p.count & 255)]
        h += p
        _ = h.withUnsafeBytes { write(fd, $0.baseAddress, $0.count) }
    }
    func readFull(_ n: Int) -> [UInt8]? {
        var b = [UInt8](repeating: 0, count: n), got = 0
        while got < n {
            let r = b.withUnsafeMutableBytes { read(fd, $0.baseAddress! + got, n - got) }
            if r <= 0 { return nil }
            got += r
        }
        return b
    }
    func frame() -> (UInt8, [UInt8])? {
        guard let h = readFull(5) else { return nil }
        let n = Int(h[1]) << 24 | Int(h[2]) << 16 | Int(h[3]) << 8 | Int(h[4])
        guard let p = n == 0 ? [] : readFull(n) else { return nil }
        return (h[0], p)
    }
    func json(_ o: [String: Any]) { send(UInt8(ascii: "J"), Array(try! JSONSerialization.data(withJSONObject: o))) }
}

// MARK: - the surface view

final class SurfaceView: NSView {
    var surface: ghostty_surface_t?
    override var acceptsFirstResponder: Bool { true }

    override func viewDidMoveToWindow() { super.viewDidMoveToWindow(); resize() }
    override func setFrameSize(_ s: NSSize) { super.setFrameSize(s); resize() }
    func resize() {
        guard let surface, let w = window else { return }
        let scale = w.backingScaleFactor
        ghostty_surface_set_content_scale(surface, scale, scale)
        ghostty_surface_set_size(surface, UInt32(bounds.width * scale), UInt32(bounds.height * scale))
    }

    func mods(_ f: NSEvent.ModifierFlags) -> ghostty_input_mods_e {
        var m: UInt32 = 0
        if f.contains(.shift) { m |= GHOSTTY_MODS_SHIFT.rawValue }
        if f.contains(.control) { m |= GHOSTTY_MODS_CTRL.rawValue }
        if f.contains(.option) { m |= GHOSTTY_MODS_ALT.rawValue }
        if f.contains(.command) { m |= GHOSTTY_MODS_SUPER.rawValue }
        return ghostty_input_mods_e(rawValue: m)
    }

    func key(_ e: NSEvent, _ action: ghostty_input_action_e) {
        guard let surface else { return }
        var k = ghostty_input_key_s()
        k.action = action
        k.mods = mods(e.modifierFlags)
        k.keycode = UInt32(e.keyCode)
        k.unshifted_codepoint = e.charactersIgnoringModifiers?.unicodeScalars.first?.value ?? 0
        let chars = e.characters ?? ""
        let printable = (chars.unicodeScalars.first?.value ?? 0) >= 0x20 && !e.modifierFlags.contains(.control)
        if action == GHOSTTY_ACTION_PRESS && printable {
            chars.withCString { k.text = $0; _ = ghostty_surface_key(surface, k) }
        } else {
            _ = ghostty_surface_key(surface, k)
        }
    }
    override func keyDown(with e: NSEvent) { key(e, GHOSTTY_ACTION_PRESS) }
    override func keyUp(with e: NSEvent) { key(e, GHOSTTY_ACTION_RELEASE) }
    override func becomeFirstResponder() -> Bool { if let surface { ghostty_surface_set_focus(surface, true) }; return true }
}

final class App: NSObject, NSApplicationDelegate {
    var window: NSWindow!
    var app: ghostty_app_t?
    let view = SurfaceView(frame: NSRect(x: 0, y: 0, width: 1000, height: 640))
    var conn: DaemonConn?

    func applicationDidFinishLaunching(_ n: Notification) {
        let t0 = Date()
        if ghostty_init(UInt(CommandLine.argc), CommandLine.unsafeArgv) != GHOSTTY_SUCCESS { log("ghostty_init failed"); exit(1) }
        guard let cfg = ghostty_config_new() else { log("config failed"); exit(1) }
        ghostty_config_load_default_files(cfg) // the owner's ~/.config/ghostty, read-only
        ghostty_config_finalize(cfg)
        log("config diagnostics: \(ghostty_config_diagnostics_count(cfg))")
        var rt = ghostty_runtime_config_s(
            userdata: Unmanaged.passUnretained(self).toOpaque(),
            supports_selection_clipboard: false,
            wakeup_cb: { ud in
                let me = Unmanaged<App>.fromOpaque(ud!).takeUnretainedValue()
                DispatchQueue.main.async { if let a = me.app { ghostty_app_tick(a) } }
            },
            action_cb: { _, _, _ in false },
            read_clipboard_cb: { _, _, _, _, _, _ in GHOSTTY_CLIPBOARD_READ_UNAVAILABLE },
            confirm_read_clipboard_cb: { _, _, _, _ in },
            write_clipboard_cb: { _, _, _, _, _ in },
            close_surface_cb: { _, _ in })
        app = ghostty_app_new(&rt, cfg)
        guard let app else { log("ghostty_app_new failed"); exit(1) }

        window = NSWindow(contentRect: NSRect(x: 160, y: 160, width: 1000, height: 640),
                          styleMask: [.titled, .closable, .resizable], backing: .buffered, defer: false)
        window.title = "ghostty probe - \(mode) - pane \(paneId)"
        window.contentView = view
        window.makeKeyAndOrderFront(nil)

        var sc = ghostty_surface_config_new()
        sc.platform_tag = GHOSTTY_PLATFORM_MACOS
        sc.platform = ghostty_platform_u(macos: ghostty_platform_macos_s(nsview: Unmanaged.passUnretained(view).toOpaque()))
        sc.scale_factor = window.backingScaleFactor
        sc.context = GHOSTTY_SURFACE_CONTEXT_WINDOW
        var envs: [ghostty_env_var_s] = []
        let k = strdup("AMUX_SOCK"), v = strdup(sock)
        envs.append(ghostty_env_var_s(key: k!, value: v!))
        if mode == "host" {
            sc.backend = GHOSTTY_SURFACE_IO_BACKEND_HOST_MANAGED
            sc.receive_userdata = Unmanaged.passUnretained(self).toOpaque()
            sc.receive_buffer = { ud, p, n in // keys and replies from the surface, to the pane
                let me = Unmanaged<App>.fromOpaque(ud!).takeUnretainedValue()
                me.conn?.send(UInt8(ascii: "I"), Array(UnsafeBufferPointer(start: p, count: n)))
            }
            sc.receive_resize = { ud, cols, rows, _, _ in
                let me = Unmanaged<App>.fromOpaque(ud!).takeUnretainedValue()
                me.conn?.json(["op": "resize", "cols": Int(cols), "rows": Int(rows)])
            }
            view.surface = envs.withUnsafeMutableBufferPointer { b in
                sc.env_vars = b.baseAddress; sc.env_var_count = b.count
                return ghostty_surface_new(app, &sc)
            }
            startHost()
        } else {
            let cmd = strdup("\(amuxBin) attach \(paneId)")
            sc.command = UnsafePointer(cmd)
            view.surface = envs.withUnsafeMutableBufferPointer { b in
                sc.env_vars = b.baseAddress; sc.env_var_count = b.count
                return ghostty_surface_new(app, &sc)
            }
        }
        log("surface \(view.surface == nil ? "FAILED" : "created") in \(String(format: "%.0f", Date().timeIntervalSince(t0) * 1000)) ms")
        view.resize()
        window.makeFirstResponder(view)
        NSApp.activate(ignoringOtherApps: true)
        if let out { script(out) }
    }

    func startHost() {
        guard let c = DaemonConn(path: sock) else { log("cannot connect to \(sock)"); return }
        conn = c
        let sz = view.surface.map { ghostty_surface_size($0) }
        c.json(["op": "subscribe", "id": paneId, "a": 1, "cols": Int(sz?.columns ?? 100), "rows": Int(sz?.rows ?? 30)])
        Thread.detachNewThread {
            guard let (_, p) = c.frame(),
                  let rep = try? JSONSerialization.jsonObject(with: Data(p)) as? [String: Any] else { log("bad subscribe reply"); return }
            let redraw = Data(base64Encoded: rep["data"] as? String ?? "") ?? Data()
            DispatchQueue.main.async { self.feed(Array(redraw)) }
            while let (t, p) = c.frame() {
                if t == UInt8(ascii: "O") { DispatchQueue.main.async { self.feed(p) } }
            }
            log("daemon stream ended")
        }
    }

    func feed(_ b: [UInt8]) {
        guard let s = view.surface else { return }
        b.withUnsafeBufferPointer { if let p = $0.baseAddress { ghostty_surface_write_buffer(s, p, UInt($0.count)) } }
    }

    // Scripted check: type a line through real key events, screenshot, read the screen back.
    func script(_ out: String) {
        func at(_ t: Double, _ f: @escaping () -> Void) { DispatchQueue.main.asyncAfter(deadline: .now() + t, execute: f) }
        func type(_ s: String) {
            let codes: [Character: UInt16] = ["e": 14, "c": 8, "h": 4, "o": 31, " ": 49, "g": 5, "s": 1, "t": 17, "y": 16, "-": 27, "k": 40, "\r": 36]
            for ch in s {
                for ty in [NSEvent.EventType.keyDown, .keyUp] {
                    if let e = NSEvent.keyEvent(with: ty, location: .zero, modifierFlags: [], timestamp: 0, windowNumber: window.windowNumber,
                                                context: nil, characters: String(ch), charactersIgnoringModifiers: String(ch), isARepeat: false, keyCode: codes[ch] ?? 0) {
                        NSApp.postEvent(e, atStart: false)
                    }
                }
            }
        }
        at(2.0) { type("echo ghostty-ok\r") }
        at(3.5) {
            let p = Process()
            p.executableURL = URL(fileURLWithPath: "/usr/sbin/screencapture")
            p.arguments = ["-x", "-o", "-l\(self.window.windowNumber)", out + "/ghostty-\(mode).png"]
            try? p.run(); p.waitUntilExit()
            let q = Process()
            q.executableURL = URL(fileURLWithPath: "/bin/ps")
            q.arguments = ["-o", "rss=", "-p", "\(ProcessInfo.processInfo.processIdentifier)"]
            let pipe = Pipe(); q.standardOutput = pipe
            try? q.run(); q.waitUntilExit()
            log("rss_kb=\(String(decoding: pipe.fileHandleForReading.readDataToEndOfFile(), as: UTF8.self).trimmingCharacters(in: .whitespacesAndNewlines))")
            NSApp.terminate(nil)
        }
    }
}

MainActor.assumeIsolated {
    let a = NSApplication.shared
    let d = App()
    a.delegate = d
    a.setActivationPolicy(.regular)
    a.run()
}
