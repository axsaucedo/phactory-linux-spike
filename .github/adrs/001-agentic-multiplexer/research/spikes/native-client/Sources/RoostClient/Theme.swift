// The owner's Ghostty font and theme, read-only (from the round 2 window spike).
import AppKit
import SwiftTerm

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

