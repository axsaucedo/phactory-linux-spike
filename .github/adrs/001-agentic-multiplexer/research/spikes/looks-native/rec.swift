// Record ONE window by its id to an mp4 through ScreenCaptureKit, and say how
// many different frames the screen showed per second and how evenly.
// usage: rec <window id> <seconds> <out.mp4 | -> [fps]
import AVFoundation
import Foundation
import ScreenCaptureKit

let a = CommandLine.arguments
let wid = CGWindowID(UInt32(a[1])!), secs = Double(a[2])!, out = a[3]
let fps = a.count > 4 ? Int32(a[4])! : 60

final class Sink: NSObject, SCStreamOutput {
    var w: AVAssetWriter?, i: AVAssetWriterInput?, times: [Double] = []
    func stream(_ s: SCStream, didOutputSampleBuffer sb: CMSampleBuffer, of type: SCStreamOutputType) {
        guard type == .screen, let att = CMSampleBufferGetSampleAttachmentsArray(sb, createIfNecessary: false) as? [[SCStreamFrameInfo: Any]],
              let raw = att.first?[.status] as? Int, SCFrameStatus(rawValue: raw) == .complete else { return }
        let t = CMSampleBufferGetPresentationTimeStamp(sb)
        times.append(t.seconds)
        guard let w, let i else { return }
        if w.status == .unknown { w.startWriting(); w.startSession(atSourceTime: t) }
        if i.isReadyForMoreMediaData { i.append(sb) }
    }
}
_ = CGMainDisplayID() // a compiled tool has no window server connection until it asks
let sink = Sink(), sem = DispatchSemaphore(value: 0)
Task {
    let c = try await SCShareableContent.excludingDesktopWindows(false, onScreenWindowsOnly: false)
    guard let win = c.windows.first(where: { $0.windowID == wid }) else { print("window not found"); exit(1) }
    let cfg = SCStreamConfiguration()
    cfg.width = Int(win.frame.width) * 2; cfg.height = Int(win.frame.height) * 2
    cfg.minimumFrameInterval = CMTime(value: 1, timescale: fps)
    cfg.showsCursor = false; cfg.queueDepth = 8
    if out != "-" {
        try? FileManager.default.removeItem(atPath: out)
        sink.w = try AVAssetWriter(outputURL: URL(fileURLWithPath: out), fileType: .mp4)
        sink.i = AVAssetWriterInput(mediaType: .video, outputSettings: [AVVideoCodecKey: AVVideoCodecType.h264, AVVideoWidthKey: cfg.width, AVVideoHeightKey: cfg.height,
            AVVideoCompressionPropertiesKey: [AVVideoAverageBitRateKey: 24_000_000]])
        sink.i!.expectsMediaDataInRealTime = true
        sink.w!.add(sink.i!)
    }
    let s = SCStream(filter: SCContentFilter(desktopIndependentWindow: win), configuration: cfg, delegate: nil)
    try s.addStreamOutput(sink, type: .screen, sampleHandlerQueue: DispatchQueue(label: "cap"))
    try await s.startCapture()
    try await Task.sleep(nanoseconds: UInt64(secs * 1e9))
    try await s.stopCapture()
    if let w = sink.w, w.status == .writing { sink.i!.markAsFinished(); await w.finishWriting() }
    // Gaps inside movement only: a gap over 50 ms means nothing changed.
    let g = zip(sink.times.dropFirst(), sink.times).map { ($0 - $1) * 1000 }.filter { $0 < 50 }.sorted()
    if g.isEmpty { print("frames \(sink.times.count)") } else {
        print(String(format: "frames %d, while moving: median gap %.1f ms (%.0f fps), p95 %.1f, max %.1f", sink.times.count, g[g.count/2], 1000/g[g.count/2], g[g.count*95/100], g[g.count-1]))
    }
    sem.signal()
}
sem.wait()
