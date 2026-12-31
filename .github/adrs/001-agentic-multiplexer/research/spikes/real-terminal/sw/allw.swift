import CoreGraphics
let ws = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as! [[String: Any]]
for w in ws { let o = (w[kCGWindowOwnerName as String] as? String) ?? ""; let b = w[kCGWindowBounds as String] as! [String: Any]
 print(w[kCGWindowNumber as String]!, w[kCGWindowLayer as String]!, o, "\"\((w[kCGWindowName as String] as? String) ?? "")\"", b["Width"]!, b["Height"]!) }
