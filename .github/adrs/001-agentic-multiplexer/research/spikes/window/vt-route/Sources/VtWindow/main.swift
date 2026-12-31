// Route B: libghostty-vt holds the terminal state, this NSView draws cells with
// CoreText one cell at a time. No GPU, no IME, no selection: the point is to
// measure how much a hand-made renderer costs to reach "usable".
import AppKit
import VtGlue

final class VtView: NSView {
    var vt: UnsafeMutableRawPointer!
    var fd: Int32 = -1
    var cols = 80, rows = 24
    let font = NSFontManager.shared.font(withFamily: "Menlo", traits: [], weight: 5, size: 12)
        ?? NSFont.monospacedSystemFont(ofSize: 12, weight: .regular)
    lazy var cw: CGFloat = ceil(("M" as NSString).size(withAttributes: [.font: font]).width)
    lazy var ch: CGFloat = ceil(font.ascender - font.descender + font.leading)
    var cells: [VCell] = []
    var source: DispatchSourceRead?
    override var isFlipped: Bool { true }
    override var acceptsFirstResponder: Bool { true }

    func start() {
        let me = Unmanaged.passUnretained(self).toOpaque()
        vt = vt_new(Int32(cols), Int32(rows), { ud, data, len in
            let v = Unmanaged<VtView>.fromOpaque(ud!).takeUnretainedValue()
            _ = write(v.fd, data, len)   // replies to terminal queries go back to the program
        }, me)
        var pid: Int32 = 0
        fd = vt_spawn("/bin/zsh", "-f", Int32(cols), Int32(rows), &pid)
        let s = DispatchSource.makeReadSource(fileDescriptor: fd, queue: .main)
        s.setEventHandler { [weak self] in
            guard let self else { return }
            var buf = [UInt8](repeating: 0, count: 65536)
            let n = read(self.fd, &buf, buf.count)
            if n <= 0 { s.cancel(); return }
            vt_write(self.vt, buf, n)
            self.needsDisplay = true
        }
        s.resume(); source = s
    }

    override func setFrameSize(_ newSize: NSSize) {
        super.setFrameSize(newSize)
        guard vt != nil else { return }
        let c = max(10, Int(newSize.width / cw)), r = max(3, Int(newSize.height / ch))
        if c == cols && r == rows { return }
        cols = c; rows = r
        var ws = winsize(ws_row: UInt16(r), ws_col: UInt16(c), ws_xpixel: 0, ws_ypixel: 0)
        _ = ioctl(fd, TIOCSWINSZ, &ws)
        vt_resize(vt, Int32(c), Int32(r), Int32(cw), Int32(ch))
        needsDisplay = true
    }

    func color(_ c: (UInt8, UInt8, UInt8)) -> NSColor {
        NSColor(srgbRed: CGFloat(c.0) / 255, green: CGFloat(c.1) / 255, blue: CGFloat(c.2) / 255, alpha: 1)
    }

    override func draw(_ dirtyRect: NSRect) {
        guard vt != nil else { return }
        cells = Array(repeating: VCell(), count: cols * rows)
        var dfg: (UInt8, UInt8, UInt8) = (0, 0, 0), dbg: (UInt8, UInt8, UInt8) = (0, 0, 0)
        let cur = withUnsafeMutablePointer(to: &dfg) { f in withUnsafeMutablePointer(to: &dbg) { b in
            f.withMemoryRebound(to: UInt8.self, capacity: 3) { fp in b.withMemoryRebound(to: UInt8.self, capacity: 3) { bp in
                vt_snapshot(vt, &cells, Int32(cols), Int32(rows), fp, bp) } } } }
        color(dbg).setFill(); bounds.fill()
        for y in 0..<rows {
            for x in 0..<cols {
                let c = cells[y * cols + x]
                let r = NSRect(x: CGFloat(x) * cw, y: CGFloat(y) * ch, width: cw * (c.wide == 1 ? 2 : 1), height: ch)
                var fg = c.has_fg != 0 ? color(c.fg) : color(dfg), bg = c.has_bg != 0 ? color(c.bg) : nil
                if c.flags & 16 != 0 { let t = fg; fg = bg ?? color(dbg); bg = t }   // inverse
                if let bg { bg.setFill(); r.fill() }
                guard c.n > 0 else { continue }
                var s = ""
                withUnsafeBytes(of: c.cp) { raw in
                    for i in 0..<Int(c.n) { if let u = Unicode.Scalar(raw.load(fromByteOffset: i * 4, as: UInt32.self)) { s.unicodeScalars.append(u) } }
                }
                var f = font
                if c.flags & 1 != 0 { f = NSFontManager.shared.convert(f, toHaveTrait: .boldFontMask) }
                if c.flags & 2 != 0 { f = NSFontManager.shared.convert(f, toHaveTrait: .italicFontMask) }
                if c.flags & 4 != 0 { fg = fg.withAlphaComponent(0.5) }
                (s as NSString).draw(at: r.origin, withAttributes: [.font: f, .foregroundColor: fg])
            }
        }
        if cur >= 0 {
            NSColor(srgbRed: 0, green: 0.69, blue: 1, alpha: 0.7).setFill()
            NSRect(x: CGFloat(cur & 0xffff) * cw, y: CGFloat(cur >> 16) * ch, width: cw, height: ch).fill()
        }
    }

    override func keyDown(with e: NSEvent) {
        var bytes: [UInt8]
        switch e.keyCode {
        case 123: bytes = [27, 91, 68]; case 124: bytes = [27, 91, 67]
        case 125: bytes = [27, 91, 66]; case 126: bytes = [27, 91, 65]
        default:
            if e.modifierFlags.contains(.option), let raw = e.charactersIgnoringModifiers { bytes = [27] + Array(raw.utf8) }
            else { bytes = Array((e.characters ?? "").utf8) }
        }
        _ = write(fd, bytes, bytes.count)
    }
}

MainActor.assumeIsolated {
    let app = NSApplication.shared
    app.setActivationPolicy(.regular)
    let w = NSWindow(contentRect: NSRect(x: 160, y: 160, width: 800, height: 480), styleMask: [.titled, .closable, .resizable], backing: .buffered, defer: false)
    w.title = "roost vt-route spike"
    let v = VtView(frame: w.contentView!.bounds)
    v.autoresizingMask = [.width, .height]
    w.contentView!.addSubview(v)
    v.cols = Int(v.bounds.width / v.cw); v.rows = Int(v.bounds.height / v.ch)
    v.start()
    w.makeKeyAndOrderFront(nil); w.makeFirstResponder(v)
    app.activate(ignoringOtherApps: true)
    if let out = ProcessInfo.processInfo.environment["ROOST_OUT"] {
        let demo = "printf '\\e[1mbold\\e[0m \\e[2mfaint\\e[0m \\e[3mitalic\\e[0m \\e[7minverse\\e[0m\\n'; for i in {0..15}; do printf \"\\e[48;5;${i}m  \"; done; printf '\\e[0m\\n\\e[38;2;255;120;0mtruecolor\\e[0m wide: 日本語 中文|\\nemoji: 👍| ❤️| 👨‍👩‍👧| 🇩🇪|\\nbox: ┌──┬──┐ ligatures: -> => !=\\n'; stty size\n"
        DispatchQueue.main.asyncAfter(deadline: .now() + 1) { _ = write(v.fd, demo, demo.utf8.count) }
        DispatchQueue.main.asyncAfter(deadline: .now() + 2.5) {
            let p = Process(); p.executableURL = URL(fileURLWithPath: "/usr/sbin/screencapture")
            p.arguments = ["-x", "-o", "-l\(w.windowNumber)", out + "/vt-route.png"]; try? p.run(); p.waitUntilExit()
            w.setFrame(NSRect(x: 160, y: 160, width: 560, height: 360), display: true)
            _ = write(v.fd, "clear; stty size\n", 17)
        }
        DispatchQueue.main.asyncAfter(deadline: .now() + 4) {
            let p = Process(); p.executableURL = URL(fileURLWithPath: "/usr/sbin/screencapture")
            p.arguments = ["-x", "-o", "-l\(w.windowNumber)", out + "/vt-route-resized.png"]; try? p.run(); p.waitUntilExit()
            app.terminate(nil)
        }
    }
    app.run()
}
