// Cmd-K quick switcher: live panes first, then past Claude sessions from the
// round 2 session index (read-only). Type to filter, arrows, Enter, Escape.
import AppKit
import SQLite3

func pastSessions() -> [Switcher.Item] {
    let path = env["ROOST_SX"] ?? (plist["RoostSx"] as? String) ?? ""
    var db: OpaquePointer?
    guard !path.isEmpty, sqlite3_open_v2(path, &db, SQLITE_OPEN_READONLY, nil) == SQLITE_OK else { return [] }
    defer { sqlite3_close(db) }
    var st: OpaquePointer?
    let q = "select id, cwd, coalesce(title, first_prompt, ''), \"end\" from s where harness='claude' and coalesce(parent, '') in ('', '0') order by \"end\" desc limit 300"
    guard sqlite3_prepare_v2(db, q, -1, &st, nil) == SQLITE_OK else { return [] }
    defer { sqlite3_finalize(st) }
    var out: [Switcher.Item] = []
    func col(_ i: Int32) -> String { sqlite3_column_text(st, i).map { String(cString: $0) } ?? "" }
    let df = DateFormatter()
    df.dateFormat = "MMM d HH:mm"
    while sqlite3_step(st) == SQLITE_ROW {
        let when = df.string(from: Date(timeIntervalSince1970: Double(sqlite3_column_int64(st, 3))))
        let title = col(2).replacingOccurrences(of: "\n", with: " ")
        out.append(Switcher.Item(text: "↺  " + String(title.prefix(80)), detail: "\((col(1) as NSString).lastPathComponent) · \(when)",
                                 session: col(0), cwd: col(1)))
    }
    return out
}

final class Switcher: NSObject, NSTableViewDataSource, NSTableViewDelegate, NSSearchFieldDelegate {
    struct Item { var text: String; var detail: String; var pane: Int? = nil; var session: String? = nil; var cwd: String? = nil }
    let panel = NSPanel(contentRect: NSRect(x: 0, y: 0, width: 620, height: 380), styleMask: [.titled, .fullSizeContentView],
                        backing: .buffered, defer: false)
    let field = NSSearchField()
    let table = NSTableView()
    let all: [Item]
    var shown: [Item]
    let pick: (Item) -> Void

    init(items: [Item], parent: NSWindow, pick: @escaping (Item) -> Void) {
        all = items; shown = items; self.pick = pick
        super.init()
        panel.titlebarAppearsTransparent = true
        panel.titleVisibility = .hidden
        let col = NSTableColumn(identifier: .init("c"))
        table.addTableColumn(col)
        table.headerView = nil
        table.rowHeight = 34
        table.dataSource = self
        table.delegate = self
        table.target = self
        table.doubleAction = #selector(choose)
        let sc = NSScrollView()
        sc.documentView = table
        sc.hasVerticalScroller = true
        field.placeholderString = "Panes and past sessions"
        field.delegate = self
        let stack = NSStackView(views: [field, sc])
        stack.orientation = .vertical
        stack.edgeInsets = NSEdgeInsets(top: 30, left: 12, bottom: 12, right: 12)
        panel.contentView = stack
        let f = parent.frame
        panel.setFrameOrigin(NSPoint(x: f.midX - 310, y: f.midY - 120))
        table.reloadData()
        table.selectRowIndexes([0], byExtendingSelection: false)
        panel.makeKeyAndOrderFront(nil)
        panel.makeFirstResponder(field)
    }

    func numberOfRows(in t: NSTableView) -> Int { shown.count }
    func tableView(_ t: NSTableView, viewFor c: NSTableColumn?, row: Int) -> NSView? {
        let it = shown[row]
        let s = NSMutableAttributedString(string: it.text, attributes: [.font: NSFont.systemFont(ofSize: 13)])
        s.append(NSAttributedString(string: "\n" + it.detail, attributes: [.font: NSFont.systemFont(ofSize: 10.5), .foregroundColor: NSColor.secondaryLabelColor]))
        let l = NSTextField(labelWithAttributedString: s)
        l.lineBreakMode = .byTruncatingTail
        return l
    }

    func controlTextDidChange(_ n: Notification) {
        let q = field.stringValue.lowercased()
        shown = q.isEmpty ? all : all.filter { ($0.text + " " + $0.detail).lowercased().contains(q) }
        table.reloadData()
        table.selectRowIndexes([0], byExtendingSelection: false)
    }

    func control(_ c: NSControl, textView: NSTextView, doCommandBy sel: Selector) -> Bool {
        let r = table.selectedRow
        switch sel {
        case #selector(NSResponder.moveDown(_:)): table.selectRowIndexes([min(r + 1, shown.count - 1)], byExtendingSelection: false)
        case #selector(NSResponder.moveUp(_:)): table.selectRowIndexes([max(r - 1, 0)], byExtendingSelection: false)
        case #selector(NSResponder.insertNewline(_:)): choose()
        case #selector(NSResponder.cancelOperation(_:)): panel.close()
        default: return false
        }
        table.scrollRowToVisible(table.selectedRow)
        return true
    }

    @objc func choose() {
        let r = table.selectedRow
        panel.close()
        if shown.indices.contains(r) { pick(shown[r]) }
    }
}
