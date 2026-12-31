// What the GPU and the CPU take of the whole machine, in watts, and how fast the GPU runs, without root: the counters
// that Activity Monitor's own numbers come from (IOReport, a private library, read only). Not ours alone: take
// before and after in turns.       usage: power SECONDS [TIMES]
import Foundation
let lib = dlopen("/usr/lib/libIOReport.dylib", RTLD_NOW)
func f<T>(_ n: String, _ t: T.Type) -> T { unsafeBitCast(dlsym(lib, n)!, to: t) }
typealias Dict = CFMutableDictionary
let channels = f("IOReportCopyChannelsInGroup", (@convention(c) (CFString, CFString?, UInt64, UInt64, UInt64) -> Unmanaged<Dict>?).self)
let merge = f("IOReportMergeChannels", (@convention(c) (Dict, Dict, CFTypeRef?) -> Void).self)
let subscribe = f("IOReportCreateSubscription", (@convention(c) (UnsafeRawPointer?, Dict, UnsafeMutablePointer<Unmanaged<Dict>?>, UInt64, CFTypeRef?) -> OpaquePointer?).self)
let sample = f("IOReportCreateSamples", (@convention(c) (OpaquePointer, Dict, CFTypeRef?) -> Unmanaged<CFDictionary>?).self)
let delta = f("IOReportCreateSamplesDelta", (@convention(c) (CFDictionary, CFDictionary, CFTypeRef?) -> Unmanaged<CFDictionary>?).self)
let str = { (n: String) in f(n, (@convention(c) (CFDictionary) -> Unmanaged<CFString>?).self) }
let group = str("IOReportChannelGetGroup"), name = str("IOReportChannelGetChannelName"), unit = str("IOReportChannelGetUnitLabel"), sub = str("IOReportChannelGetSubGroup")
let value = f("IOReportSimpleGetIntegerValue", (@convention(c) (CFDictionary, UnsafeMutablePointer<Int32>?) -> Int64).self)
let states = f("IOReportStateGetCount", (@convention(c) (CFDictionary) -> Int32).self), stay = f("IOReportStateGetResidency", (@convention(c) (CFDictionary, Int32) -> Int64).self)
let stateName = f("IOReportStateGetNameForIndex", (@convention(c) (CFDictionary, Int32) -> Unmanaged<CFString>?).self)
let all = channels("Energy Model" as CFString, nil, 0, 0, 0)!.takeRetainedValue()
if let g = channels("GPU Stats" as CFString, "GPU Performance States" as CFString, 0, 0, 0) { merge(all, g.takeRetainedValue(), nil) }
var got: Unmanaged<Dict>?
let s = subscribe(nil, all, &got, 0, nil)!, ch = got!.takeUnretainedValue()
let secs = Double(CommandLine.arguments[1])!, times = CommandLine.arguments.count > 2 ? Int(CommandLine.arguments[2])! : 1
for _ in 0..<times {
    let a = sample(s, ch, nil)!.takeRetainedValue(), t = Date(); Thread.sleep(forTimeInterval: secs)
    let b = sample(s, ch, nil)!.takeRetainedValue(), dt = Date().timeIntervalSince(t), d = delta(a, b, nil)!.takeRetainedValue() as NSDictionary
    var out: [String: Double] = [:], ps = ""
    for c in d["IOReportChannels"] as! [NSDictionary] {
        let c = c as CFDictionary, g = group(c)?.takeUnretainedValue() as String? ?? "", n = name(c)?.takeUnretainedValue() as String? ?? ""
        if g == "Energy Model" {
            let u = (unit(c)?.takeUnretainedValue() as String? ?? "").trimmingCharacters(in: .whitespaces), k = u == "mJ" ? 1e-3 : u == "uJ" ? 1e-6 : 1e-9
            if ProcessInfo.processInfo.environment["ALL"] != nil || ["GPU Energy"].contains(n) { out[n + (ProcessInfo.processInfo.environment["ALL"] != nil ? "[\(u)]" : ""), default: 0] += Double(value(c, nil)) * k / dt }
        } else if n == "GPUPH" {
            let r = (0..<states(c)).map { Double(stay(c, $0)) }, sum = max(r.reduce(0, +), 1)
            ps = r.enumerated().filter { $0.1 / sum > 0.005 }.map { "\(stateName(c, Int32($0.0))!.takeUnretainedValue() as String) \(Int((100 * $0.1 / sum).rounded()))%" }.joined(separator: " ")
        }
    }
    print(out.sorted { $0.key < $1.key }.map { String(format: "%@ %.3f W", $0.key, $0.value) }.joined(separator: "  "), " states:", ps); fflush(stdout)
}
