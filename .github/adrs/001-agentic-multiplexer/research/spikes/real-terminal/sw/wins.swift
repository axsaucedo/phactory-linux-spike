import CoreGraphics
import Foundation
let a = CommandLine.arguments
if a.count > 1 && a[1] == "perm" {
  print("postEvent:", CGPreflightPostEventAccess(), "listenEvent:", CGPreflightListenEventAccess(), "screen:", CGPreflightScreenCaptureAccess())
  exit(0)
}
let ws = CGWindowListCopyWindowInfo([.optionAll], kCGNullWindowID) as! [[String: Any]]
for w in ws {
  let o = (w[kCGWindowOwnerName as String] as? String) ?? ""
  if (w[kCGWindowLayer as String] as? Int) != 0 { continue }
  if a.dropFirst().contains(where: { o.lowercased().contains($0.lowercased()) }) {
    let b = w[kCGWindowBounds as String] as! [String: Any]
    print(w[kCGWindowNumber as String]!, o, w[kCGWindowOwnerPID as String]!, "\"\((w[kCGWindowName as String] as? String) ?? "")\"", b["Width"]!, b["Height"]!, (w[kCGWindowIsOnscreen as String] as? Bool) == true ? "on" : "off")
  }
}
