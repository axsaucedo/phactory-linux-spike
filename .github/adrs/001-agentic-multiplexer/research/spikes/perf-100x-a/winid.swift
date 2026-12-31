// Windows of one process, shown or not: winid <pid>   prints id, shown 0/1, x y w h
import CoreGraphics
import Foundation
let pid = Int(CommandLine.arguments[1])!
for w in CGWindowListCopyWindowInfo([.optionAll], kCGNullWindowID) as! [[String: Any]] where (w[kCGWindowOwnerPID as String] as? Int) == pid && (w[kCGWindowLayer as String] as? Int) == 0 {
    let b = w[kCGWindowBounds as String] as! [String: Any]
    if (b["Height"] as! Double) > 100 { print(w[kCGWindowNumber as String]!, w[kCGWindowIsOnscreen as String] ?? 0, b["X"]!, b["Y"]!, b["Width"]!, b["Height"]!) }
}
