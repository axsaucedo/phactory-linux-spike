// Talking to the daemon. Relay mode needs no protocol code: every pane view
// runs `amux attach <id>` as its local process, and everything else here
// shells out to the amux command line (list, new, layout, events).
import Foundation

let env = ProcessInfo.processInfo.environment
let plist = Bundle.main.infoDictionary ?? [:]
let amuxBin = env["AMUX_BIN"] ?? (plist["AmuxBin"] as? String) ?? "amux"
let amuxSock = env["AMUX_SOCK"] ?? (plist["AmuxSock"] as? String) ?? (NSHomeDirectory() + "/.r3-native-client.sock")

@discardableResult
func amux(_ args: [String]) -> String {
    let p = Process()
    p.executableURL = URL(fileURLWithPath: amuxBin)
    p.arguments = args
    var e = env
    e["AMUX_SOCK"] = amuxSock
    p.environment = e
    let out = Pipe()
    p.standardOutput = out
    p.standardError = FileHandle.nullDevice
    do { try p.run() } catch { return "" }
    let d = out.fileHandleForReading.readDataToEndOfFile()
    p.waitUntilExit()
    return String(decoding: d, as: UTF8.self)
}

struct Status: Codable { var state: String; var kind: String?; var msg: String?; var app: String? }
struct PaneInfo: Codable {
    var id: Int; var pid: Int; var argv: [String]; var cwd: String
    var cols: Int; var rows: Int; var exited: Bool; var status: Status; var title: String?
}
struct Event: Codable { var pane: Int; var status: Status; var exited: Bool? }

func listPanes() -> [PaneInfo] {
    let d = Data(amux(["list", "-json"]).utf8)
    return ((try? JSONDecoder().decode([PaneInfo]?.self, from: d)) ?? nil)?.sorted { $0.id < $1.id } ?? []
}

/// Streams status events (`amux events`) on a background thread.
func followEvents(_ handle: @escaping (Event) -> Void) {
    Thread.detachNewThread {
        while true {
            let p = Process()
            p.executableURL = URL(fileURLWithPath: amuxBin)
            p.arguments = ["events", "-stdin"]
            p.standardInput = Pipe() // closes when the app dies, which ends the child
            var e = env
            e["AMUX_SOCK"] = amuxSock
            p.environment = e
            let out = Pipe()
            p.standardOutput = out
            guard (try? p.run()) != nil else { sleep(2); continue }
            var buf = Data()
            while true {
                let d = out.fileHandleForReading.availableData
                if d.isEmpty { break }
                buf.append(d)
                while let nl = buf.firstIndex(of: 10) {
                    let line = String(decoding: buf[buf.startIndex..<nl], as: UTF8.self)
                    buf = Data(buf[(nl + 1)...])
                    // "15:04:05.000 {json}"
                    if let sp = line.firstIndex(of: " "),
                       let ev = try? JSONDecoder().decode(Event.self, from: Data(line[line.index(after: sp)...].utf8)) {
                        DispatchQueue.main.async { handle(ev) }
                    }
                }
            }
            p.waitUntilExit()
            sleep(1) // daemon restarted or gone: retry
        }
    }
}

/// The current folder of a pane's process (its shell), for "new pane here".
func cwdOf(pid: Int) -> String? {
    var info = proc_vnodepathinfo()
    let n = proc_pidinfo(Int32(pid), PROC_PIDVNODEPATHINFO, 0, &info, Int32(MemoryLayout<proc_vnodepathinfo>.size))
    guard n > 0 else { return nil }
    return withUnsafePointer(to: info.pvi_cdir.vip_path) {
        $0.withMemoryRebound(to: CChar.self, capacity: Int(MAXPATHLEN)) { String(cString: $0) }
    }
}

// MARK: - Layout, stored in the daemon as an opaque JSON blob

final class Node: Codable {
    var pane: Int?
    var web: String?
    var dir: String?      // "h" side by side, "v" stacked
    var kids: [Node]?
    init(pane: Int) { self.pane = pane }
    init(web: String) { self.web = web }
    init(dir: String, kids: [Node]) { self.dir = dir; self.kids = kids }

    var panes: [Int] { if let p = pane { return [p] }; return (kids ?? []).flatMap { $0.panes } }

    /// Drops panes that no longer exist; a split left with one child collapses.
    func pruned(_ alive: Set<Int>) -> Node? {
        if let p = pane { return alive.contains(p) ? self : nil }
        if web != nil { return self }
        let k = (kids ?? []).compactMap { $0.pruned(alive) }
        if k.isEmpty || k.allSatisfy({ $0.web != nil }) { return nil }
        if k.count == 1 { return k[0] }
        kids = k
        return self
    }

    /// Splits the leaf holding `target`, putting `new` after it.
    func splitting(_ target: Int, with new: Node, dir d: String) -> Node {
        if pane == target { return Node(dir: d, kids: [self, new]) }
        guard var k = kids else { return self }
        if dir == d, let i = k.firstIndex(where: { $0.pane == target }) {
            k.insert(new, at: i + 1)
        } else {
            k = k.map { $0.splitting(target, with: new, dir: d) }
        }
        kids = k
        return self
    }
}

final class Tab: Codable {
    var root: Node
    var focus: Int?
    init(root: Node) { self.root = root; focus = root.panes.first }
}

final class Layout: Codable {
    var tabs: [Tab] = []
    var active = 0
    static func load() -> Layout {
        let s = amux(["layout"]).trimmingCharacters(in: .whitespacesAndNewlines)
        return (try? JSONDecoder().decode(Layout.self, from: Data(s.utf8))) ?? Layout()
    }
    func save() {
        if let d = try? JSONEncoder().encode(self) { amux(["layout", String(decoding: d, as: UTF8.self)]) }
    }
}
