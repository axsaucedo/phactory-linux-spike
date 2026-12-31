// Scripted check, run only when ROOST_OUT is set: types through real key
// events, prints colours and wide characters, fakes agent status, resizes,
// takes window screenshots and dumps each pane's text, then quits.
import AppKit
import SwiftTerm
import UserNotifications

@MainActor
struct Script {
    let app: App
    var out: String { app.out! }

    func at(_ t: Double, _ f: @escaping @MainActor () -> Void) {
        DispatchQueue.main.asyncAfter(deadline: .now() + t) { MainActor.assumeIsolated { f() } }
    }

    func typeKeys(_ s: String) {
        let w = app.window!
        for ch in s {
            let c = String(ch)
            let code: UInt16 = ch == "\r" ? 36 : 0
            for type in [NSEvent.EventType.keyDown, .keyUp] {
                if let e = NSEvent.keyEvent(with: type, location: .zero, modifierFlags: [], timestamp: ProcessInfo.processInfo.systemUptime,
                                            windowNumber: w.windowNumber, context: nil, characters: c,
                                            charactersIgnoringModifiers: c, isARepeat: false, keyCode: code) {
                    w.sendEvent(e)
                }
            }
        }
    }

    // One key chord as AppKit would deliver it: chars, chars without modifiers, flags, key code.
    func chord(_ c: String, _ raw: String, _ mods: NSEvent.ModifierFlags, _ code: UInt16) {
        let w = app.window!
        for type in [NSEvent.EventType.keyDown, .keyUp] {
            if let e = NSEvent.keyEvent(with: type, location: .zero, modifierFlags: mods, timestamp: ProcessInfo.processInfo.systemUptime,
                                        windowNumber: w.windowNumber, context: nil, characters: c,
                                        charactersIgnoringModifiers: raw, isARepeat: false, keyCode: code) { w.sendEvent(e) }
        }
    }

    // ROOST_CASE=keys: what bytes reach the program for the chords agents care about.
    // ROOST_CASE=claude: does a real Claude Code report OSC 7501 status through SwiftTerm's reply?
    func runCase(_ name: String) {
        if name == "keys" {
            at(1.0) { typeKeys("od -c\r") }
            at(1.5) {
                chord("∫", "b", .option, 11)          // option-b, should be ESC b with option-as-alt
                chord("\u{1}", "a", .control, 0)     // ctrl-a
                chord("\r", "\r", .shift, 36)        // shift-return, the classic agent newline
                chord("\u{1}", "A", [.control, .shift], 0) // ctrl-shift-a
                chord("\u{1b}", "\u{1b}", [], 53)      // escape
                typeKeys("\r")
                chord("\u{4}", "d", .control, 2)      // ctrl-d ends od
            }
            at(3.0) { dump("keys"); NSApp.terminate(nil) }
        } else if name == "claude" {
            let dir = ProcessInfo.processInfo.environment["ROOST_CLAUDE_DIR"]!
            at(1.0) { send(1, "cd \(dir) && $HOME/.local/bin/claude --setting-sources project,local\n") }
            at(12.0) { shot("3-claude"); dump("claude") }
            at(13.0) { send(1, "\u{3}"); }
            at(13.5) { send(1, "\u{3}"); }
            at(15.0) { dump("claude-after"); NSApp.terminate(nil) }
        }
    }

    func send(_ i: Int, _ s: String) { app.panes[i].term?.send(data: ArraySlice(Array(s.utf8))) }

    func shot(_ name: String) {
        let p = Process()
        p.executableURL = URL(fileURLWithPath: "/usr/sbin/screencapture")
        p.arguments = ["-x", "-o", "-l\(app.window.windowNumber)", out + "/" + name + ".png"]
        try? p.run(); p.waitUntilExit()
        app.log("shot \(name) rc=\(p.terminationStatus)")
    }

    func dump(_ tag: String) {
        for p in app.panes {
            // Exercises selection too: select everything, read it back as text.
            guard let v = p.term else { continue }
            v.selectAll()
            let text = v.getSelection() ?? "<no selection>"
            FileManager.default.createFile(atPath: out + "/\(tag)-\(p.id).txt", contents: text.data(using: .utf8))
        }
    }

    func run() {
        if let c = ProcessInfo.processInfo.environment["ROOST_CASE"] { runCase(c); return }
        let demo = """
        clear; printf '\\e[1mbold\\e[0m \\e[2mfaint\\e[0m \\e[3mitalic\\e[0m \\e[4munderline\\e[0m \\e[7minverse\\e[0m\\n'; \
        for i in {0..15}; do printf "\\e[48;5;${i}m  "; done; printf '\\e[0m\\n'; \
        for i in {16..51}; do printf "\\e[48;5;${i}m "; done; printf '\\e[0m\\n'; \
        printf '\\e[38;2;255;120;0mtruecolor orange\\e[0m  wide: 日本語 中文 한국어|\\n'; \
        printf 'emoji: 👍| ❤️| 👨‍👩‍👧| 🇩🇪| ⚛️|  combining: é ñ\\n'; \
        printf 'box: ┌──┬──┐ ▏▎▍▌ ⣿ \\ue0b0 ligatures: -> => != ===\\n'; stty size

        """
        at(1.0) {
            try? "\(app.window.windowNumber)".write(toFile: out + "/winid", atomically: true, encoding: .utf8)
            typeKeys("echo typed-ok\r")
        }
        at(2.0) { send(0, demo) }
        at(2.2) {
            send(1, "printf '\\e]7501;state=working:app=demo\\a'; sleep 1; printf '\\e]7501;state=blocked:kind=permission:app=demo\\a'; sleep 1; printf '\\e]777;notify;Roost spike;OSC 777 from pane 2\\a'; echo status-sent\n")
        }
        at(4.0) {
            UNUserNotificationCenter.current().getNotificationSettings { st in
                app.log("notify-settings auth=\(st.authorizationStatus.rawValue) alert=\(st.alertSetting.rawValue)")
            }
        }
        at(5.0) { shot("1-two-panes"); dump("a") }
        at(5.5) {
            var f = app.window.frame
            f.size = NSSize(width: 960, height: 520)
            app.window.setFrame(f, display: true)
        }
        at(6.5) { send(0, "clear; stty size\n") }
        at(7.5) { shot("2-resized"); dump("b") }
        at(8.0) { app.focus(id: "p2") }
        at(8.5) { typeKeys("echo focused-p2\r") }
        at(9.5) { dump("c"); NSApp.terminate(nil) }
    }
}
