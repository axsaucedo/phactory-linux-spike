// How much of a window of ours can be seen, 0 to 100: seen PID. Ghostty draws nothing in a window that is wholly covered,
// and then its GPU time says nothing. Reads only where windows are, never whose or what is in them.
import CoreGraphics
import Foundation
let pid = Int32(CommandLine.arguments[1])!
let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID) as! [[String: Any]]   // front to back
func box(_ w: [String: Any]) -> CGRect { CGRect(dictionaryRepresentation: w[kCGWindowBounds as String] as! CFDictionary)! }
var above: [CGRect] = [], ours: CGRect?
for w in list {
    if (w[kCGWindowOwnerPID as String] as? Int32) == pid { if box(w).width > 200 { ours = box(w); break } else { continue } }
    if (w[kCGWindowAlpha as String] as? Double ?? 1) > 0.9 { above.append(box(w)) }
}
guard let o = ours else { print(0); exit(0) }
let screens = { () -> [CGRect] in var n: UInt32 = 0; CGGetActiveDisplayList(0, nil, &n); var d = [CGDirectDisplayID](repeating: 0, count: Int(n)); CGGetActiveDisplayList(n, &d, &n); return CGDisplayIsAsleep(CGMainDisplayID()) != 0 ? [] : d.map(CGDisplayBounds) }()
var seen = 0
for i in 0..<50 { for j in 0..<50 {
    let p = CGPoint(x: o.minX + (Double(i) + 0.5) * o.width / 50, y: o.minY + (Double(j) + 0.5) * o.height / 50)
    if screens.contains(where: { $0.contains(p) }) && !above.contains(where: { $0.contains(p) }) { seen += 1 }
} }
print((seen * 100 + 2499) / 2500)
