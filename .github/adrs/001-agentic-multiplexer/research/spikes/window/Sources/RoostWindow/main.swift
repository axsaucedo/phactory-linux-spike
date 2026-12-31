// Window spike: one native window, terminal panes in a split, a sidebar with
// a status dot per pane, a web pane, and a clickable macOS notification.
// Built on SwiftTerm (AppKit view + local pty). Not product code.
import AppKit
import SwiftTerm
import UserNotifications
import WebKit

// MARK: - Ghostty config (read-only, a small subset)

struct Theme {
    var fontFamilies: [String] = []
    var fontSize: CGFloat = 13
    var background: NSColor?
    var foreground: NSColor?
    var cursor: NSColor?
    var selection: NSColor?
    var palette: [Int: NSColor] = [:]
    var optionAsAlt = false
    var sources: [String] = []

    static func hex(_ s: String) -> NSColor? {
        var t = s.trimmingCharacters(in: .whitespaces)
        if t.hasPrefix("#") { t.removeFirst() }
        guard t.count == 6, let v = UInt32(t, radix: 16) else { return nil }
        return NSColor(srgbRed: CGFloat((v >> 16) & 0xff) / 255, green: CGFloat((v >> 8) & 0xff) / 255,
                       blue: CGFloat(v & 0xff) / 255, alpha: 1)
    }

    // Reads key = value lines, following config-file and theme the way Ghostty does (roughly).
    static func load() -> Theme {
        var t = Theme()
        let home = NSHomeDirectory()
        let dir = home + "/.config/ghostty"
        var themeName: String?
        func read(_ path: String, isTheme: Bool = false) {
            guard let text = try? String(contentsOfFile: path, encoding: .utf8) else { return }
            t.sources.append(path)
            for raw in text.split(separator: "\n") {
                let line = raw.trimmingCharacters(in: .whitespaces)
                guard !line.hasPrefix("#"), let eq = line.firstIndex(of: "=") else { continue }
                let key = line[..<eq].trimmingCharacters(in: .whitespaces)
                var val = line[line.index(after: eq)...].trimmingCharacters(in: .whitespaces)
                if val.hasPrefix("\"") && val.hasSuffix("\"") && val.count >= 2 { val = String(val.dropFirst().dropLast()) }
                switch key {
                case "config-file": read(val.hasPrefix("/") ? val : dir + "/" + val)
                case "theme" where !isTheme: themeName = val
                case "font-family": t.fontFamilies.append(val)
                case "font-size": if let v = Double(val) { t.fontSize = CGFloat(v) }
                case "background": t.background = hex(val)
                case "foreground": t.foreground = hex(val)
                case "cursor-color": t.cursor = hex(val)
                case "selection-background": t.selection = hex(val)
                case "macos-option-as-alt": t.optionAsAlt = (val == "true" || val == "left" || val == "right")
                case "palette":
                    let p = val.split(separator: "=", maxSplits: 1)
                    if p.count == 2, let i = Int(p[0]), let c = hex(String(p[1])) { t.palette[i] = c }
                default: break
                }
            }
        }
        for p in [dir + "/config", home + "/Library/Application Support/com.mitchellh.ghostty/config.ghostty",
                  home + "/Library/Application Support/com.mitchellh.ghostty/config"]
        where FileManager.default.fileExists(atPath: p) { read(p) }
        if let name = themeName {
            for p in [dir + "/themes/" + name, "/Applications/Ghostty.app/Contents/Resources/ghostty/themes/" + name]
            where FileManager.default.fileExists(atPath: p) { read(p, isTheme: true); break }
        }
        return t
    }

    func font() -> NSFont {
        for fam in fontFamilies {
            if let f = NSFontManager.shared.font(withFamily: fam, traits: [], weight: 5, size: fontSize) { return f }
        }
        return NSFont.monospacedSystemFont(ofSize: fontSize, weight: .regular)
    }

    func apply(to v: TerminalView) {
        v.font = font()
        if let c = foreground { v.nativeForegroundColor = c }
        if let c = background { v.nativeBackgroundColor = c }
        if let c = cursor { v.caretColor = c }
        if let c = selection { v.selectedTextBackgroundColor = c }
        if palette.count >= 16 {
            let cols = (0..<16).map { i -> SwiftTerm.Color in
                let c = palette[i]!.usingColorSpace(.sRGB)!
                return SwiftTerm.Color(red: UInt16(c.redComponent * 65535), green: UInt16(c.greenComponent * 65535),
                                       blue: UInt16(c.blueComponent * 65535))
            }
            v.installColors(cols)
        }
        v.optionAsMetaKey = optionAsAlt
    }
}

// MARK: - Panes

final class Pane {
    let id: String
    var name: String
    let view: NSView
    var term: LocalProcessTerminalView? { view as? LocalProcessTerminalView }
    var state = "none"   // OSC 7501 state, or "exited"
    init(id: String, name: String, view: NSView) { self.id = id; self.name = name; self.view = view }
}

final class App: NSObject, NSApplicationDelegate, LocalProcessTerminalViewDelegate, UNUserNotificationCenterDelegate {
    var window: NSWindow!
    let theme = Theme.load()
    var panes: [Pane] = []
    let sidebar = NSStackView()
    let content = NSSplitView()
    let canNotify = Bundle.main.bundleIdentifier != nil
    let out = ProcessInfo.processInfo.environment["ROOST_OUT"]

    func log(_ s: String) {
        FileHandle.standardError.write((s + "\n").data(using: .utf8)!)
        if let out, let h = FileHandle(forWritingAtPath: out + "/events.log") ?? {
            FileManager.default.createFile(atPath: out + "/events.log", contents: nil); return FileHandle(forWritingAtPath: out + "/events.log") }() {
            h.seekToEndOfFile(); h.write((s + "\n").data(using: .utf8)!); h.closeFile()
        }
    }

    func applicationDidFinishLaunching(_ n: Notification) {
        window = NSWindow(contentRect: NSRect(x: 120, y: 120, width: 1280, height: 720),
                          styleMask: [.titled, .closable, .resizable, .miniaturizable], backing: .buffered, defer: false)
        window.title = "roost window spike"
        window.backgroundColor = theme.background ?? .black
        window.appearance = NSAppearance(named: .darkAqua)

        sidebar.orientation = .vertical
        sidebar.alignment = .leading
        sidebar.spacing = 6
        sidebar.edgeInsets = NSEdgeInsets(top: 12, left: 10, bottom: 12, right: 10)
        let side = NSVisualEffectView()
        side.material = .sidebar
        side.addSubview(sidebar)
        sidebar.translatesAutoresizingMaskIntoConstraints = false
        NSLayoutConstraint.activate([sidebar.topAnchor.constraint(equalTo: side.topAnchor),
                                     sidebar.leadingAnchor.constraint(equalTo: side.leadingAnchor),
                                     sidebar.trailingAnchor.constraint(equalTo: side.trailingAnchor)])
        side.widthAnchor.constraint(greaterThanOrEqualToConstant: 170).isActive = true

        content.isVertical = true
        content.dividerStyle = .thin
        let outer = NSSplitView()
        outer.isVertical = true
        outer.dividerStyle = .thin
        outer.addArrangedSubview(side)
        outer.addArrangedSubview(content)
        window.contentView = outer

        addTerminal(name: "shell 1")
        addTerminal(name: "shell 2")
        if let url = ProcessInfo.processInfo.environment["ROOST_WEB"] { addWeb(url: url) }
        window.makeKeyAndOrderFront(nil)
        outer.setPosition(180, ofDividerAt: 0)
        NSApp.activate(ignoringOtherApps: true)
        window.makeFirstResponder(panes[0].view)

        if canNotify {
            UNUserNotificationCenter.current().delegate = self
            UNUserNotificationCenter.current().requestAuthorization(options: [.alert, .sound]) { ok, err in
                self.log("notify-auth granted=\(ok) error=\(String(describing: err))")
            }
        } else { log("notify: no bundle id, running as a bare binary, notifications disabled") }
        log("theme sources: \(theme.sources.map { ($0 as NSString).lastPathComponent }) font=\(theme.font().fontName) optionAsAlt=\(theme.optionAsAlt)")
        if out != nil { Script(app: self).run() }
    }

    func addTerminal(name: String) {
        let v = LocalProcessTerminalView(frame: NSRect(x: 0, y: 0, width: 500, height: 600))
        theme.apply(to: v)
        v.processDelegate = self
        let p = Pane(id: "p\(panes.count + 1)", name: name, view: v)
        panes.append(p)
        content.addArrangedSubview(v)
        // zsh -f: never load the user's rc here.
        var env = Terminal.getEnvironmentVariables(termName: "xterm-256color")
        env.append("ROOST_PANE=\(p.id)")
        env.append("PS1=%1~ %# ")
        v.startProcess(executable: "/bin/zsh", args: ["-f"], environment: env, execName: "-zsh",
                       currentDirectory: NSHomeDirectory())
        refreshSidebar()
    }

    func addWeb(url: String) {
        let w = WKWebView(frame: NSRect(x: 0, y: 0, width: 500, height: 600))
        if url.hasPrefix("/") { w.loadFileURL(URL(fileURLWithPath: url), allowingReadAccessTo: URL(fileURLWithPath: url).deletingLastPathComponent()) }
        else { w.load(URLRequest(url: URL(string: url)!)) }
        let p = Pane(id: "p\(panes.count + 1)", name: "web", view: w)
        p.state = "web"
        panes.append(p)
        content.addArrangedSubview(w)
        refreshSidebar()
    }

    func pane(for v: NSView) -> Pane? { panes.first { $0.view === v } }

    func refreshSidebar() {
        sidebar.arrangedSubviews.forEach { $0.removeFromSuperview() }
        let head = NSTextField(labelWithString: "SESSIONS")
        head.font = .systemFont(ofSize: 10, weight: .semibold)
        head.textColor = .secondaryLabelColor
        sidebar.addArrangedSubview(head)
        for p in panes {
            let dot: NSColor = switch p.state {
            case "working": .systemBlue
            case "blocked": .systemOrange
            case "done", "idle": .systemGreen
            case "error", "exited": .systemRed
            case "web": .systemPurple
            default: .tertiaryLabelColor
            }
            let s = NSMutableAttributedString(string: "● ", attributes: [.foregroundColor: dot, .font: NSFont.systemFont(ofSize: 13)])
            s.append(NSAttributedString(string: p.name, attributes: [.foregroundColor: NSColor.labelColor, .font: NSFont.systemFont(ofSize: 13)]))
            s.append(NSAttributedString(string: "  " + p.state, attributes: [.foregroundColor: NSColor.secondaryLabelColor, .font: NSFont.systemFont(ofSize: 11)]))
            let b = NSButton(title: "", target: self, action: #selector(focusFromSidebar(_:)))
            b.attributedTitle = s
            b.isBordered = false
            b.identifier = NSUserInterfaceItemIdentifier(p.id)
            sidebar.addArrangedSubview(b)
        }
    }

    @objc func focusFromSidebar(_ b: NSButton) { focus(id: b.identifier!.rawValue) }

    func focus(id: String) {
        guard let p = panes.first(where: { $0.id == id }) else { return }
        NSApp.activate(ignoringOtherApps: true)
        window.makeKeyAndOrderFront(nil)
        window.makeFirstResponder(p.view)
        log("focus \(id) firstResponder=\(window.firstResponder === p.view)")
    }

    func notify(_ p: Pane, title: String, body: String) {
        log("notify \(p.id) '\(title)' '\(body)'")
        guard canNotify else { return }
        let c = UNMutableNotificationContent()
        c.title = title
        c.subtitle = p.name
        c.body = body
        c.userInfo = ["pane": p.id]
        UNUserNotificationCenter.current().add(UNNotificationRequest(identifier: UUID().uuidString, content: c, trigger: nil)) { err in
            self.log("notify-add error=\(String(describing: err))")
        }
    }

    // A click on the banner lands here: focus the pane that sent it.
    func userNotificationCenter(_ c: UNUserNotificationCenter, didReceive r: UNNotificationResponse, withCompletionHandler done: @escaping () -> Void) {
        if let id = r.notification.request.content.userInfo["pane"] as? String { DispatchQueue.main.async { self.focus(id: id) } }
        done()
    }
    func userNotificationCenter(_ c: UNUserNotificationCenter, willPresent n: UNNotification, withCompletionHandler done: @escaping (UNNotificationPresentationOptions) -> Void) {
        done([.banner, .sound])
    }

    // MARK: LocalProcessTerminalViewDelegate
    func sizeChanged(source: LocalProcessTerminalView, newCols: Int, newRows: Int) {
        if let p = pane(for: source) { log("size \(p.id) \(newCols)x\(newRows)") }
    }
    func setTerminalTitle(source: LocalProcessTerminalView, title: String) {}
    func hostCurrentDirectoryUpdate(source: TerminalView, directory: String?) {}
    func processTerminated(source: TerminalView, exitCode: Int32?) {
        guard let p = pane(for: source) else { return }
        p.state = "exited"; refreshSidebar()
    }
    func programStatusChanged(source: TerminalView, records: [TerminalProgramStatus]) {
        guard let p = pane(for: source) else { return }
        let old = p.state
        p.state = records.first(where: { $0.id.isEmpty })?.state.rawValue ?? records.first?.state.rawValue ?? "none"
        log("status \(p.id) \(old) -> \(p.state)")
        refreshSidebar()
        if p.state != old, p.state == "blocked" || p.state == "done" {
            notify(p, title: p.state == "blocked" ? "Needs you" : "Finished", body: records.first?.message ?? p.state)
        }
    }
    func notificationPosted(source: LocalProcessTerminalView, title: String, body: String) {
        if let p = pane(for: source) { notify(p, title: title, body: body) }
    }
    func applicationShouldTerminateAfterLastWindowClosed(_ s: NSApplication) -> Bool { true }
}

MainActor.assumeIsolated {
    let app = NSApplication.shared
    let delegate = App()
    app.delegate = delegate
    app.setActivationPolicy(.regular)
    app.run()
}
