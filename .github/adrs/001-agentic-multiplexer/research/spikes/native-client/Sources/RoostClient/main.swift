// Round 3 native client spike: a Mac window that is only a VIEWER of panes
// owned by the amux daemon. Tabs holding split panes, layout kept in the
// daemon, a status sidebar, notifications that focus the pane, a Cmd-K
// switcher and a web pane. Not product code.
import AppKit
import SwiftTerm
import UserNotifications
import WebKit

/// One pane on screen: a SwiftTerm view whose local process is the relay
/// `amux attach <id>`. Quitting the app kills the relay, never the pane.
final class PaneView: LocalProcessTerminalView {
    var paneId = 0
}

/// A stack that lays out from the top inside a scroll view.
final class TopStack: NSStackView { override var isFlipped: Bool { true } }

final class App: NSObject, NSApplicationDelegate, LocalProcessTerminalViewDelegate, UNUserNotificationCenterDelegate {
    var window: NSWindow!
    let theme = Theme.load()
    var layout = Layout()
    var info: [Int: PaneInfo] = [:]
    var views: [Int: PaneView] = [:]
    var webs: [ObjectIdentifier: WKWebView] = [:]
    let sidebar = TopStack()
    let mode = NSSegmentedControl(labels: ["Tabs", "Needs me"], trackingMode: .selectOne, target: nil, action: nil)
    let content = NSView()
    var prefix = false
    var switcher: Switcher?
    var focusObs: NSKeyValueObservation?
    let canNotify = Bundle.main.bundleIdentifier != nil
    let out = env["ROOST_OUT"]

    func log(_ s: String) {
        FileHandle.standardError.write((s + "\n").data(using: .utf8)!)
        guard let out else { return }
        let path = out + "/events.log"
        if !FileManager.default.fileExists(atPath: path) { FileManager.default.createFile(atPath: path, contents: nil) }
        if let h = FileHandle(forWritingAtPath: path) { h.seekToEndOfFile(); h.write((s + "\n").data(using: .utf8)!); h.closeFile() }
    }

    // MARK: start

    func applicationDidFinishLaunching(_ n: Notification) {
        window = NSWindow(contentRect: NSRect(x: 100, y: 100, width: 1400, height: 820),
                          styleMask: [.titled, .closable, .resizable, .miniaturizable], backing: .buffered, defer: false)
        window.title = "roost"
        window.backgroundColor = theme.background ?? .black
        window.appearance = NSAppearance(named: .darkAqua)

        let side = NSVisualEffectView()
        side.material = .sidebar
        mode.selectedSegment = 0
        mode.target = self
        mode.action = #selector(refreshSidebar)
        sidebar.orientation = .vertical
        sidebar.alignment = .leading
        sidebar.spacing = 2
        let scroll = NSScrollView()
        scroll.documentView = sidebar
        scroll.drawsBackground = false
        scroll.hasVerticalScroller = true
        for v in [mode, scroll] as [NSView] { v.translatesAutoresizingMaskIntoConstraints = false; side.addSubview(v) }
        sidebar.translatesAutoresizingMaskIntoConstraints = false
        NSLayoutConstraint.activate([
            mode.topAnchor.constraint(equalTo: side.topAnchor, constant: 10),
            mode.centerXAnchor.constraint(equalTo: side.centerXAnchor),
            scroll.topAnchor.constraint(equalTo: mode.bottomAnchor, constant: 8),
            scroll.leadingAnchor.constraint(equalTo: side.leadingAnchor, constant: 8),
            scroll.trailingAnchor.constraint(equalTo: side.trailingAnchor),
            scroll.bottomAnchor.constraint(equalTo: side.bottomAnchor),
            sidebar.topAnchor.constraint(equalTo: scroll.contentView.topAnchor),
            sidebar.leadingAnchor.constraint(equalTo: scroll.contentView.leadingAnchor),
            sidebar.widthAnchor.constraint(equalTo: scroll.contentView.widthAnchor),
            side.widthAnchor.constraint(greaterThanOrEqualToConstant: 230),
        ])
        let outer = NSSplitView()
        outer.isVertical = true
        outer.dividerStyle = .thin
        outer.addArrangedSubview(side)
        outer.addArrangedSubview(content)
        window.contentView = outer
        window.makeKeyAndOrderFront(nil)
        outer.setPosition(250, ofDividerAt: 0)

        // Layout from the daemon, minus dead panes, plus panes it has not placed.
        for p in listPanes() where !p.exited { info[p.id] = p }
        layout = Layout.load()
        let alive = Set(info.keys)
        layout.tabs = layout.tabs.compactMap { t in t.root.pruned(alive).map { t.root = $0; return t } }
        for t in layout.tabs where !t.root.panes.contains(t.focus ?? -1) { t.focus = t.root.panes.first } // focus on a pane that died
        let placed = Set(layout.tabs.flatMap { $0.root.panes })
        for id in info.keys.sorted() where !placed.contains(id) { layout.tabs.append(Tab(root: Node(pane: id))) }
        if layout.tabs.isEmpty, let id = newPane(cwd: NSHomeDirectory()) { layout.tabs.append(Tab(root: Node(pane: id))) }
        layout.active = min(max(layout.active, 0), layout.tabs.count - 1)
        layout.save()
        showTab(layout.active)
        log("start panes=\(info.keys.sorted()) tabs=\(layout.tabs.count) font=\(theme.font().fontName)")

        followEvents { [weak self] ev in self?.onEvent(ev) }
        // Not `self?.key(e) ?? e`: a nil from key() means "swallowed", and `??` would undo it.
        NSEvent.addLocalMonitorForEvents(matching: [.keyDown, .keyUp]) { [weak self] e in
            guard let self else { return e }
            return self.key(e)
        }
        focusObs = window.observe(\.firstResponder, options: [.new]) { [weak self] w, _ in
            MainActor.assumeIsolated {
                guard let self, let v = w.firstResponder as? PaneView, self.layout.tabs.indices.contains(self.layout.active) else { return }
                let t = self.layout.tabs[self.layout.active]
                if t.focus != v.paneId { t.focus = v.paneId; self.layout.save(); self.refreshSidebar() }
            }
        }
        NSApp.activate(ignoringOtherApps: true)
        if canNotify {
            UNUserNotificationCenter.current().delegate = self
            UNUserNotificationCenter.current().requestAuthorization(options: [.alert, .sound]) { ok, err in
                self.log("notify-auth granted=\(ok) error=\(String(describing: err))")
            }
        }
        if out != nil { Script(app: self).run() }
    }

    // MARK: panes and tabs

    func newPane(cwd: String) -> Int? {
        let id = Int(amux(["new", "-cwd", cwd, "-env", "PS1=%1~ %# ", "--", "/bin/zsh", "-f"]).trimmingCharacters(in: .whitespacesAndNewlines))
        if let id { info[id] = listPanes().first { $0.id == id } }
        return id
    }

    func view(for id: Int) -> PaneView {
        if let v = views[id] { return v }
        let v = PaneView(frame: NSRect(x: 0, y: 0, width: 600, height: 400))
        v.paneId = id
        theme.apply(to: v)
        if env["ROOST_METAL"] == "1" { try? v.setUseMetal(true) }
        v.processDelegate = self
        views[id] = v
        var e = Terminal.getEnvironmentVariables(termName: "xterm-256color")
        e.append("AMUX_SOCK=\(amuxSock)")
        v.startProcess(executable: amuxBin, args: ["attach", "\(id)"], environment: e, execName: nil)
        return v
    }

    func build(_ n: Node) -> NSView {
        if let id = n.pane { return view(for: id) }
        if let url = n.web {
            if let w = webs[ObjectIdentifier(n)] { return w }
            let w = WKWebView(frame: NSRect(x: 0, y: 0, width: 600, height: 400))
            if url.hasPrefix("/") { w.loadFileURL(URL(fileURLWithPath: url), allowingReadAccessTo: URL(fileURLWithPath: url).deletingLastPathComponent()) }
            else if let u = URL(string: url) { w.load(URLRequest(url: u)) }
            webs[ObjectIdentifier(n)] = w
            return w
        }
        let s = NSSplitView()
        s.isVertical = n.dir == "h"
        s.dividerStyle = .thin
        for k in n.kids ?? [] { s.addArrangedSubview(build(k)) }
        return s
    }

    /// Equal sizes, top-down (a split's children need its frame first).
    func equalize(_ v: NSView) {
        guard let s = v as? NSSplitView else { return }
        let n = s.arrangedSubviews.count
        let total = s.isVertical ? s.bounds.width : s.bounds.height
        for i in 0..<(n - 1) { s.setPosition(total * CGFloat(i + 1) / CGFloat(n), ofDividerAt: i) }
        s.layoutSubtreeIfNeeded()
        s.arrangedSubviews.forEach(equalize)
    }

    func showTab(_ i: Int) {
        guard layout.tabs.indices.contains(i) else { return }
        layout.active = i
        content.subviews.forEach { $0.removeFromSuperview() }
        let t = layout.tabs[i]
        let v = build(t.root)
        v.frame = content.bounds
        v.autoresizingMask = [.width, .height]
        content.addSubview(v)
        content.layoutSubtreeIfNeeded()
        equalize(v)
        if let f = t.focus ?? t.root.panes.first { window.makeFirstResponder(views[f]) }
        window.title = "roost - tab \(i + 1) of \(layout.tabs.count) - \(folder(t.focus ?? t.root.panes.first ?? 0))"
        layout.save()
        refreshSidebar()
    }

    var focused: Int? { (window.firstResponder as? PaneView)?.paneId }
    /// The pane keys act on: the focused one, else the tab's remembered focus.
    var current: Int? { focused ?? layout.tabs[layout.active].focus ?? layout.tabs[layout.active].root.panes.first }

    func folder(_ id: Int) -> String {
        guard let p = info[id] else { return "?" }
        return ((cwdOf(pid: p.pid) ?? p.cwd) as NSString).lastPathComponent
    }

    func split(_ dir: String) {
        guard let cur = current, let p = info[cur], let id = newPane(cwd: cwdOf(pid: p.pid) ?? p.cwd) else { return }
        let t = layout.tabs[layout.active]
        t.root = t.root.splitting(cur, with: Node(pane: id), dir: dir)
        t.focus = id
        showTab(layout.active)
    }

    func newTab() {
        let cwd = current.flatMap { info[$0] }.map { cwdOf(pid: $0.pid) ?? $0.cwd } ?? NSHomeDirectory()
        guard let id = newPane(cwd: cwd) else { return }
        layout.tabs.insert(Tab(root: Node(pane: id)), at: layout.active + 1)
        showTab(layout.active + 1)
    }

    func addWeb(_ url: String) {
        guard let cur = current else { return }
        let t = layout.tabs[layout.active]
        t.root = t.root.splitting(cur, with: Node(web: url), dir: "h")
        showTab(layout.active)
    }

    func nextPane() {
        let ids = layout.tabs[layout.active].root.panes
        guard let cur = focused, let i = ids.firstIndex(of: cur) else { return }
        window.makeFirstResponder(views[ids[(i + 1) % ids.count]])
    }

    func focus(pane id: Int) {
        guard let ti = layout.tabs.firstIndex(where: { $0.root.panes.contains(id) }) else { return }
        layout.tabs[ti].focus = id
        NSApp.activate(ignoringOtherApps: true)
        window.makeKeyAndOrderFront(nil)
        showTab(ti)
        log("focus pane \(id) tab \(ti + 1) ok=\(focused == id)")
    }

    // MARK: keys: C-a prefix (s, i, c, w, C-a), Cmd-1..9 and M-1..9 tabs, Cmd-K

    var swallowUp = Set<UInt16>()

    /// Keys we act on are swallowed whole: the key-down and its key-up.
    func key(_ e: NSEvent) -> NSEvent? {
        if e.type == .keyUp {
            if env["ROOST_KEYLOG"] != nil { log("keyup code=\(e.keyCode) swallow=\(swallowUp.contains(e.keyCode))") }
            return swallowUp.remove(e.keyCode) != nil ? nil : e
        }
        guard let r = keyDown(e) else { swallowUp.insert(e.keyCode); return nil }
        return r
    }

    func keyDown(_ e: NSEvent) -> NSEvent? {
        if let s = switcher, s.panel.isKeyWindow { return e }
        let m = e.modifierFlags.intersection([.command, .control, .option, .shift])
        let raw = e.charactersIgnoringModifiers ?? ""
        if env["ROOST_KEYLOG"] != nil { log("key raw=\(raw.debugDescription) mods=\(m.rawValue) prefix=\(prefix) fr=\(String(describing: focused))") }
        if prefix {
            prefix = false
            switch raw {
            case "s": split("h")
            case "i": split("v")
            case "c": newTab()
            case "w": askWeb()
            case "a" where m == .control: nextPane()
            default: return e
            }
            return nil
        }
        if m == .control && raw == "a" { prefix = true; return nil }
        let digits: [UInt16: Int] = [18: 1, 19: 2, 20: 3, 21: 4, 23: 5, 22: 6, 26: 7, 28: 8, 25: 9]
        if (m == .command || m == .option), let d = digits[e.keyCode] { showTab(d - 1); return nil }
        if m == .command && raw == "k" { showSwitcher(); return nil }
        return e
    }

    func askWeb() {
        let a = NSAlert()
        a.messageText = "Open a web pane"
        let f = NSTextField(frame: NSRect(x: 0, y: 0, width: 320, height: 24))
        f.stringValue = "http://localhost:3000"
        a.accessoryView = f
        a.addButton(withTitle: "Open")
        a.addButton(withTitle: "Cancel")
        if a.runModal() == .alertFirstButtonReturn { addWeb(f.stringValue) }
    }

    // MARK: status

    static let rank = ["blocked": 0, "error": 1, "done": 2, "working": 3, "idle": 4, "none": 5]

    func onEvent(_ ev: Event) {
        let old = info[ev.pane]?.status.state
        if info[ev.pane] == nil, ev.exited != true, let p = listPanes().first(where: { $0.id == ev.pane }) { info[p.id] = p }
        info[ev.pane]?.status = ev.status
        if ev.exited == true { info[ev.pane]?.exited = true }
        log("event pane=\(ev.pane) \(old ?? "-") -> \(ev.status.state) kind=\(ev.status.kind ?? "") exited=\(ev.exited ?? false)")
        refreshSidebar()
        let s = ev.status.state
        let looking = NSApp.isActive && focused == ev.pane
        if s != old, s == "blocked" || s == "done", !looking {
            notify(ev.pane, title: s == "blocked" ? "Needs you" : "Finished", body: ev.status.msg ?? s)
        }
    }

    func label(_ id: Int) -> String {
        guard let p = info[id] else { return "pane \(id)" }
        let prog = (p.argv.first.map { ($0 as NSString).lastPathComponent } ?? "")
        return "\(folder(id)) · \(prog == "zsh" ? "shell" : prog) #\(id)"
    }

    func statusLine(_ id: Int) -> String {
        guard let st = info[id]?.status else { return "" }
        if info[id]?.exited == true { return "exited" }
        var s = st.state == "none" ? "" : st.state
        if let k = st.kind, !k.isEmpty { s += " (\(k))" }
        if let m = st.msg, !m.isEmpty { s += ": " + m }
        return s
    }

    func dot(_ id: Int) -> NSColor {
        if info[id]?.exited == true { return .systemRed }
        switch info[id]?.status.state ?? "none" {
        case "working": return .systemBlue
        case "blocked": return .systemOrange
        case "done": return .systemGreen
        case "idle": return .systemTeal
        case "error": return .systemRed
        default: return .tertiaryLabelColor
        }
    }

    func row(_ id: Int, indent: CGFloat) -> NSView {
        let s = NSMutableAttributedString(string: "● ", attributes: [.foregroundColor: dot(id), .font: NSFont.systemFont(ofSize: 12)])
        let bold = layout.tabs[layout.active].root.panes.contains(id) && focused == id
        s.append(NSAttributedString(string: label(id), attributes: [.foregroundColor: NSColor.labelColor,
                                                                 .font: bold ? NSFont.boldSystemFont(ofSize: 12) : NSFont.systemFont(ofSize: 12)]))
        let st = statusLine(id)
        if !st.isEmpty {
            s.append(NSAttributedString(string: "\n   " + st, attributes: [.foregroundColor: NSColor.secondaryLabelColor, .font: NSFont.systemFont(ofSize: 10.5)]))
        }
        let b = NSButton(title: "", target: self, action: #selector(clickRow(_:)))
        b.attributedTitle = s
        b.isBordered = false
        b.alignment = .left
        b.tag = id
        b.lineBreakMode = .byTruncatingTail
        b.translatesAutoresizingMaskIntoConstraints = false
        let wrap = NSStackView(views: [b])
        wrap.edgeInsets = NSEdgeInsets(top: 0, left: indent, bottom: 0, right: 4)
        return wrap
    }

    @objc func clickRow(_ b: NSButton) { focus(pane: b.tag) }
    @objc func clickTab(_ b: NSButton) { showTab(b.tag) }

    @objc func refreshSidebar() {
        sidebar.arrangedSubviews.forEach { $0.removeFromSuperview() }
        if mode.selectedSegment == 1 {
            // Everything that wants him first: blocked, error, done; then the rest.
            let ids = layout.tabs.flatMap { $0.root.panes }.sorted {
                (App.rank[info[$0]?.status.state ?? "none"] ?? 9, $0) < (App.rank[info[$1]?.status.state ?? "none"] ?? 9, $1)
            }
            for id in ids { sidebar.addArrangedSubview(row(id, indent: 0)) }
            return
        }
        for (i, t) in layout.tabs.enumerated() {
            let worst = t.root.panes.map { App.rank[info[$0]?.status.state ?? "none"] ?? 9 }.min() ?? 9
            let title = "\(i + 1)  \(folder(t.focus ?? t.root.panes.first ?? 0))" + (worst == 0 ? "  ⚠︎" : "")
            let b = NSButton(title: title, target: self, action: #selector(clickTab(_:)))
            b.isBordered = false
            b.tag = i
            b.font = i == layout.active ? .boldSystemFont(ofSize: 12) : .systemFont(ofSize: 12)
            b.contentTintColor = i == layout.active ? .controlAccentColor : .secondaryLabelColor
            sidebar.addArrangedSubview(b)
            for id in t.root.panes { sidebar.addArrangedSubview(row(id, indent: 12)) }
        }
    }

    // MARK: notifications

    func notify(_ id: Int, title: String, body: String) {
        log("notify pane=\(id) '\(title)' '\(body)'")
        guard canNotify else { return }
        let c = UNMutableNotificationContent()
        c.title = title
        c.subtitle = label(id)
        c.body = body
        c.userInfo = ["pane": id]
        UNUserNotificationCenter.current().add(UNNotificationRequest(identifier: UUID().uuidString, content: c, trigger: nil)) { err in
            self.log("notify-add error=\(String(describing: err))")
        }
    }

    func userNotificationCenter(_ c: UNUserNotificationCenter, didReceive r: UNNotificationResponse, withCompletionHandler done: @escaping () -> Void) {
        if let id = r.notification.request.content.userInfo["pane"] as? Int { DispatchQueue.main.async { self.focus(pane: id) } }
        done()
    }
    func userNotificationCenter(_ c: UNUserNotificationCenter, willPresent n: UNNotification, withCompletionHandler done: @escaping (UNNotificationPresentationOptions) -> Void) {
        done([.banner, .sound])
    }

    // MARK: switcher

    func showSwitcher() {
        var items: [Switcher.Item] = layout.tabs.enumerated().flatMap { (i, t) in
            t.root.panes.map { id in Switcher.Item(text: "\(i + 1)  \(label(id))", detail: statusLine(id), pane: id) }
        }
        let panes = items.count
        if env["ROOST_NO_HISTORY"] == nil { items += pastSessions() }
        log("switcher items: \(panes) panes, \(items.count - panes) past sessions")
        switcher = Switcher(items: items, parent: window) { [weak self] it in
            guard let self else { return }
            if let id = it.pane { self.focus(pane: id) }
            else if let sid = it.session, let cwd = it.cwd { self.resume(sid, cwd) }
        }
    }

    /// Opens a shell tab in the session's folder with the resume command typed but not run.
    func resume(_ sid: String, _ cwd: String) {
        let dir = FileManager.default.fileExists(atPath: cwd) ? cwd : NSHomeDirectory()
        guard let id = newPane(cwd: dir) else { return }
        layout.tabs.append(Tab(root: Node(pane: id)))
        showTab(layout.tabs.count - 1)
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.5) { amux(["send", "\(id)", "claude --resume \(sid)"]) }
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ s: NSApplication) -> Bool { true }

    // MARK: LocalProcessTerminalViewDelegate (the relay process)
    func sizeChanged(source: LocalProcessTerminalView, newCols: Int, newRows: Int) {}
    func setTerminalTitle(source: LocalProcessTerminalView, title: String) {}
    func hostCurrentDirectoryUpdate(source: TerminalView, directory: String?) {}
    func processTerminated(source: TerminalView, exitCode: Int32?) {
        // The relay ended: the pane exited, or the detach chord was pressed.
        guard let v = source as? PaneView else { return }
        log("relay for pane \(v.paneId) ended code=\(String(describing: exitCode))")
        if listPanes().first(where: { $0.id == v.paneId && !$0.exited }) == nil {
            views[v.paneId] = nil
            info[v.paneId] = nil
            let alive = Set(info.keys)
            layout.tabs = layout.tabs.compactMap { t in t.root.pruned(alive).map { t.root = $0; return t } }
        for t in layout.tabs where !t.root.panes.contains(t.focus ?? -1) { t.focus = t.root.panes.first } // focus on a pane that died
            if layout.tabs.isEmpty { NSApp.terminate(nil); return }
            showTab(min(layout.active, layout.tabs.count - 1))
        }
    }
}

MainActor.assumeIsolated {
    let app = NSApplication.shared
    let delegate = App()
    app.delegate = delegate
    app.setActivationPolicy(.regular)
    app.run()
}
