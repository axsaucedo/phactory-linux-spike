// Scripted checks, run only when ROOST_OUT is set (ROOST_CASE picks one).
// Keys go in as real NSEvents through the app's event queue, so the C-a
// prefix monitor and SwiftTerm's own key handling both see them.
import AppKit
import SwiftTerm

final class Clock: @unchecked Sendable {
    let lock = NSLock()
    var t0 = 0.0
    var samples: [Double] = []
    func mark() { lock.lock(); t0 = ProcessInfo.processInfo.systemUptime; lock.unlock() }
    func hit() {
        lock.lock()
        if t0 > 0 { samples.append((ProcessInfo.processInfo.systemUptime - t0) * 1000); t0 = 0 }
        lock.unlock()
    }
}

@MainActor
struct Script {
    let app: App
    var out: String { app.out! }
    static var clock = Clock()

    func at(_ t: Double, _ f: @escaping @MainActor () -> Void) {
        DispatchQueue.main.asyncAfter(deadline: .now() + t) { MainActor.assumeIsolated { f() } }
    }

    static let codes: [Character: UInt16] = ["a": 0, "s": 1, "d": 2, "f": 3, "h": 4, "g": 5, "z": 6, "x": 7, "c": 8, "v": 9, "b": 11,
        "q": 12, "w": 13, "e": 14, "r": 15, "y": 16, "t": 17, "1": 18, "2": 19, "3": 20, "4": 21, "6": 22, "5": 23, "9": 25, "7": 26,
        "8": 28, "0": 29, "o": 31, "u": 32, "i": 34, "p": 35, "l": 37, "j": 38, "k": 40, "n": 45, "m": 46, " ": 49, "\r": 36]

    func post(_ c: String, _ raw: String, _ mods: NSEvent.ModifierFlags = [], _ code: UInt16? = nil) {
        let kc = code ?? Script.codes[raw.lowercased().first ?? "?"] ?? 0
        for type in [NSEvent.EventType.keyDown, .keyUp] {
            if let e = NSEvent.keyEvent(with: type, location: .zero, modifierFlags: mods, timestamp: ProcessInfo.processInfo.systemUptime,
                                        windowNumber: app.window.windowNumber, context: nil, characters: c,
                                        charactersIgnoringModifiers: raw, isARepeat: false, keyCode: kc) {
                NSApp.postEvent(e, atStart: false)
            }
        }
    }
    func type(_ s: String) { for ch in s { post(String(ch), String(ch)) } }
    func prefixed(_ k: String) { post("\u{1}", "a", .control); post(k, k) }

    func shot(_ name: String, _ w: NSWindow? = nil) {
        let p = Process()
        p.executableURL = URL(fileURLWithPath: "/usr/sbin/screencapture")
        p.arguments = ["-x", "-o", "-l\((w ?? app.window).windowNumber)", out + "/" + name + ".png"]
        try? p.run(); p.waitUntilExit()
        app.log("shot \(name) rc=\(p.terminationStatus)")
    }

    func write(_ name: String, _ s: String) { FileManager.default.createFile(atPath: out + "/" + name, contents: s.data(using: .utf8)) }

    /// What the window shows versus what the daemon holds, per pane.
    func dump(_ tag: String) {
        for (id, v) in app.views {
            v.selectAll()
            write("\(tag)-view-\(id).txt", v.getSelection() ?? "")
            v.selectNone()
            write("\(tag)-daemon-\(id).txt", amux(["text", "\(id)"]))
        }
    }

    func sh(_ cmd: String) -> String {
        let p = Process()
        p.executableURL = URL(fileURLWithPath: "/bin/sh")
        p.arguments = ["-c", cmd]
        let o = Pipe(); p.standardOutput = o
        try? p.run()
        let d = o.fileHandleForReading.readDataToEndOfFile()
        p.waitUntilExit()
        return String(decoding: d, as: UTF8.self)
    }

    func memory(_ tag: String) {
        let me = ProcessInfo.processInfo.processIdentifier
        let r = sh("echo app; ps -o rss=,command= -p \(me); echo relays; ps -o rss=,command= -p $(pgrep -d, -P \(me) amux) ; echo webkit; ps -axo rss=,command= | grep -i 'WebContent' | grep -v grep | head -3")
        write("mem-\(tag).txt", r)
    }

    func run() {
        let c = env["ROOST_CASE"] ?? "build"
        app.log("script case \(c)")
        switch c {
        case "build": build()
        case "reopen": reopen()
        case "input": input()
        case "claude": claude()
        case "history": // open Cmd-K with past sessions, type a filter, close; no screenshots (titles are private)
            at(1.5) { post("k", "k", .command) }
            at(2.5) { type("proj") }
            at(3.0) { app.log("filtered rows: \(app.switcher?.shown.count ?? -1)"); post("\u{1b}", "\u{1b}", [], 53) }
            at(3.5) { NSApp.terminate(nil) }
        case "web": // a web pane beside the current tab's focused pane, kept in the layout
            at(1.5) { app.showTab(0); app.addWeb(env["ROOST_WEB"]!) }
            at(3.5) { shot("web"); app.log("layout has web: \(amux(["layout"]).contains("web"))"); NSApp.terminate(nil) }
        case "smoke": at(3.0) { shot("smoke"); NSApp.terminate(nil) }
        case "keytest":
            at(2.0) { app.showTab(0); type("echo one\r") }
            at(3.0) {
                if env["KT_DIRECT"] != nil {
                    let e = NSEvent.keyEvent(with: .keyDown, location: .zero, modifierFlags: .control, timestamp: 0, windowNumber: app.window.windowNumber, context: nil, characters: "\u{1}", charactersIgnoringModifiers: "a", isARepeat: false, keyCode: 0)!
                    NSApp.sendEvent(e)
                    app.log("sent C-a through NSApp.sendEvent directly, prefix=\(app.prefix)")
                } else if env["KT_CG"] != nil {
                    // A HID-like event posted to this process only.
                    let pid = ProcessInfo.processInfo.processIdentifier
                    for down in [true, false] {
                        let e = CGEvent(keyboardEventSource: nil, virtualKey: 0, keyDown: down)!
                        e.flags = .maskControl
                        e.postToPid(pid)
                    }
                } else { post("\u{1}", "a", .control) }
                DispatchQueue.main.asyncAfter(deadline: .now() + 1.0) { MainActor.assumeIsolated {
                    write("kt-before-z.txt", amux(["text", "\(app.focused ?? 0)"]))
                    post("z", "z")
                } }
            }
            at(4.5) { type("echo two\r") }
            at(5.5) { write("keytest.txt", amux(["text", "\(app.focused ?? 0)"])); NSApp.terminate(nil) }
        default: break
        }
    }

    // From two panes in two tabs to 5 tabs and 9 panes, all by keys.
    func build() {
        var t = 2.0
        func step(_ dt: Double, _ f: @escaping @MainActor () -> Void) { t += dt; at(t, f) }
        step(0) { app.showTab(0) }
        step(0.5) { prefixed("s") }
        step(1.2) { type("echo split-right\r") }
        step(0.5) { prefixed("i") }
        step(1.2) { prefixed("c") }
        step(1.2) { prefixed("s") }
        step(1.2) { prefixed("c") }
        step(1.2) { prefixed("c") }
        step(1.2) { prefixed("i") }
        step(1.5) { app.log("tabs=\(app.layout.tabs.map { $0.root.panes })") }
        step(0.3) { post("1", "1", .command) }
        step(0.8) { app.log("after Cmd-1 active=\(app.layout.active)"); shot("b1-tab1") }
        step(0.3) { post("∞", "5", .option) }
        step(0.8) { app.log("after M-5 active=\(app.layout.active)"); post("\u{1}", "a", .control); post("\u{1}", "a", .control) }
        step(0.8) { app.log("after C-a C-a focused=\(String(describing: app.focused))") }
        step(0.3) { post("2", "2", .command) }
        step(0.8) { shot("b2-tab2"); app.mode.selectedSegment = 1; app.refreshSidebar() }
        step(0.5) { shot("b3-needs-me"); app.mode.selectedSegment = 0; app.refreshSidebar() }
        step(0.3) { post("k", "k", .command) }
        step(0.8) { if let s = app.switcher, env["ROOST_NO_HISTORY"] != nil { shot("b4-switcher", s.panel) }; post("\u{1b}", "\u{1b}", [], 53) }
        step(0.8) { app.log("switcher closed=\(!(app.switcher?.panel.isVisible ?? false))"); memory("5tabs-9panes") }
        step(0.5) { app.layout.save(); NSApp.terminate(nil) }
    }

    func reopen() {
        at(3.0) { app.log("reopen tabs=\(app.layout.tabs.map { $0.root.panes }) active=\(app.layout.active)"); app.showTab(0) }
        at(4.0) { shot("r1-tab1-reopened") }
        at(4.5) { app.showTab(4) }
        at(5.5) { shot("r2-claude-reopened") }
        at(6.0) {
            // Make every pane's view exist, then compare its text with the daemon's.
            for i in app.layout.tabs.indices { app.showTab(i) }
            app.showTab(0)
        }
        at(8.0) { dump("reopen"); NSApp.terminate(nil) }
    }

    // Typing feel, chords, wide characters, scrollback, resize, paste.
    // Setup commands go in through the daemon (amux send); only the thing
    // under test is typed as key events, so queued keys cannot race.
    func input() {
        // The last tab holds a fresh shell made with `amux new` before launch.
        let last = app.layout.tabs.count - 1
        app.showTab(last)
        let v = app.views[app.layout.tabs[last].root.panes[0]]!
        let id = "\(v.paneId)"
        let clock = Script.clock
        v.setProcessOutputHandler { clock.hit() }
        func run(_ c: String) { amux(["send", id, c + "\\n"]) }
        at(1.5) { app.window.makeFirstResponder(v); run("clear; stty -icanon -echo; cat; stty sane") }
        var t = 2.5
        for _ in 0..<100 {
            t += 0.08
            at(t) { clock.mark(); post("x", "x") }
        }
        t += 0.5
        at(t) {
            let s = clock.samples.sorted()
            let q = { (f: Double) in s.isEmpty ? -1 : s[min(s.count - 1, Int(Double(s.count) * f))] }
            app.log(String(format: "keystroke-to-echo ms n=%d p50=%.2f p90=%.2f max=%.2f", s.count, q(0.5), q(0.9), s.last ?? -1))
            amux(["key", id, "C-c"])
        }
        at(t + 0.5) { run("stty sane; clear; od -c") }
        at(t + 1.2) {
            post("∫", "b", .option)                      // option-b: ESC b with option-as-alt
            post("\u{5}", "e", .control)                 // ctrl-e
            post("\u{1b}", "\u{1b}", [], 53)             // escape
            post("\r", "\r", .shift, 36)                 // shift-return
            post("\u{4}", "d", .control)                 // ends od
        }
        at(t + 2.2) {
            write("keys-od.txt", amux(["text", id]))
            post("\u{1}", "a", .control); post("\u{1}", "a", .control) // C-a C-a: next pane
        }
        at(t + 2.6) {
            app.log("after C-a C-a in tab 1 focused=\(String(describing: app.focused)) (was \(id))")
            app.window.makeFirstResponder(v)
            run("clear; sh wide.sh")
        }
        at(t + 3.6) { shot("i1-wide"); write("wide.txt", amux(["text", id])) }
        at(t + 3.8) {
            for _ in 0..<10 {
                if let cg = CGEvent(scrollWheelEvent2Source: nil, units: .line, wheelCount: 1, wheel1: 30, wheel2: 0, wheel3: 0),
                   let e = NSEvent(cgEvent: cg) { v.scrollWheel(with: e) }
            }
        }
        at(t + 4.4) { shot("i2-scrolled-back") }
        at(t + 4.6) {
            for _ in 0..<20 {
                if let cg = CGEvent(scrollWheelEvent2Source: nil, units: .line, wheelCount: 1, wheel1: -30, wheel2: 0, wheel3: 0),
                   let e = NSEvent(cgEvent: cg) { v.scrollWheel(with: e) }
            }
            run("clear; printf '\\e[?2004h'; cat -v")
        }
        at(t + 5.4) { v.pasteText("paste one\npaste two\npaste three") }
        at(t + 6.0) {
            write("paste-shell.txt", amux(["text", id]))
            amux(["key", id, "C-c"])
            var f = app.window.frame
            f.size = NSSize(width: 1000, height: 560)
            app.window.setFrame(f, display: true)
        }
        at(t + 7.0) { run("printf '\\e[?2004l'; clear; stty size") }
        at(t + 7.8) {
            write("resize.txt", amux(["text", id]) + "\n" + amux(["list"]))
            shot("i3-resized")
            NSApp.terminate(nil)
        }
    }

    // Claude Code in tab 5: shift-enter, a three-line paste, then a real permission prompt.
    func claude() {
        guard let ti = app.layout.tabs.firstIndex(where: { t in t.root.panes.contains { app.info[$0]?.argv.first?.hasSuffix("claude") ?? false } }) else {
            app.log("no claude pane"); NSApp.terminate(nil); return
        }
        let id = app.layout.tabs[ti].root.panes.first { app.info[$0]?.argv.first?.hasSuffix("claude") ?? false }!
        at(2.0) { app.showTab(ti); app.window.makeFirstResponder(app.views[id]) }
        at(3.0) { type("first line"); post("\r", "\r", .shift, 36); type("second line") }
        at(4.5) { write("claude-shift-enter.txt", amux(["text", "\(id)"])); app.views[id]!.pasteText("pasted one\npasted two\npasted three") }
        at(6.0) {
            write("claude-paste.txt", amux(["text", "\(id)"]) + "\nstatus: " + app.statusLine(id))
            shot("c1-claude-input")
            post("\u{15}", "u", .control); post("\u{15}", "u", .control); post("\u{15}", "u", .control); post("\u{15}", "u", .control)
        }
        at(7.0) { type("Run this exact bash command and nothing else: echo native-ok > out.txt\r") }
        // Move focus away so the blocked event counts as "not looking".
        at(8.0) { app.showTab(0) }
        at(40.0) {
            write("claude-blocked.txt", amux(["text", "\(id)"]) + "\nstatus: " + app.statusLine(id))
            app.mode.selectedSegment = 1; app.refreshSidebar()
            shot("c2-blocked-sidebar")
            app.focus(pane: id)   // what a click on the notification calls
        }
        at(41.5) { shot("c3-focused-from-notification-path"); type("1") }
        at(50.0) {
            write("claude-after.txt", amux(["text", "\(id)"]) + "\nstatus: " + app.statusLine(id))
            NSApp.terminate(nil)
        }
    }
}
