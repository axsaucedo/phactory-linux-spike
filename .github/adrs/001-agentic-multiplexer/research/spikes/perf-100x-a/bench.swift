// The GPU time of one picture, as Ghostty 1.4 draws it (renderer/generic.zig drawFrameLocked): every picture a command
// buffer of its own, first a pass that fills the back texture (here a copy of a kept picture: far less than Ghostty's own
// cells and text), then one pass per shader, the last into an IOSurface. Variants take turns, so that whatever else has
// the GPU hits all alike.
// usage: bench SCENES scene[,scene] ROUNDS GAP_MS name=a.metal[+b.metal] ...     GAP_MS 0: one after the other
//        bench SCENES scene out PNGDIR name=...                                  writes what comes out, as raw rgba
import Foundation
import Metal
import IOSurface
let a = CommandLine.arguments, dir = a[1], scenes = a[2].split(separator: ",").map(String.init)
let W = 2704, H = 1698
let dev = MTLCreateSystemDefaultDevice()!, q = dev.makeCommandQueue()!
let vs = try dev.makeLibrary(source: "#include <metal_stdlib>\nusing namespace metal; vertex float4 full(uint i [[vertex_id]]) { return float4(i == 2 ? 3.0 : -1.0, i == 0 ? -3.0 : 1.0, 1.0, 1.0); }\nfragment float4 copy(float4 p [[position]], texture2d<float> t [[texture(0)]]) { return t.read(uint2(p.xy)); }", options: nil)
func pipe(_ f: MTLFunction) throws -> MTLRenderPipelineState {
    let d = MTLRenderPipelineDescriptor(); d.vertexFunction = vs.makeFunction(name: "full"); d.fragmentFunction = f; d.colorAttachments[0].pixelFormat = .bgra8Unorm
    return try dev.makeRenderPipelineState(descriptor: d)
}
let copy = try pipe(vs.makeFunction(name: "copy")!)
struct Variant { let name: String; let parts: [MTLRenderPipelineState] }
let variants = try a[5...].map { v -> Variant in
    let kv = v.split(separator: "=", maxSplits: 1).map(String.init)
    return Variant(name: kv[0], parts: kv.count < 2 ? [] : try kv[1].split(separator: "+").map { p in
        try pipe(dev.makeLibrary(source: String(contentsOfFile: String(p), encoding: .utf8), options: nil).makeFunction(name: "main0")!) })
}
func tex(_ surface: Bool) -> MTLTexture {
    let d = MTLTextureDescriptor.texture2DDescriptor(pixelFormat: .bgra8Unorm, width: W, height: H, mipmapped: false)
    d.usage = [.shaderRead, .renderTarget]; d.storageMode = .shared; d.cpuCacheMode = surface ? .defaultCache : .writeCombined
    if !surface { return dev.makeTexture(descriptor: d)! }
    let s = IOSurface(properties: [.width: W, .height: H, .bytesPerElement: 4, .pixelFormat: 0x42475241 as UInt32])!
    return dev.makeTexture(descriptor: d, iosurface: unsafeBitCast(s, to: IOSurfaceRef.self), plane: 0)!
}
let front = [tex(false), tex(false), tex(false)], back = [tex(false), tex(false), tex(false)], target = [tex(true), tex(true), tex(true)]
let samp = { () -> MTLSamplerState in let d = MTLSamplerDescriptor(); d.minFilter = .linear; d.magFilter = .linear; return dev.makeSamplerState(descriptor: d)! }()
// shadertoy.Uniforms
func uniforms(_ pal: [Int], _ t: Float) -> MTLBuffer {
    var f = [Float](repeating: 0, count: 80 + 1024 + 24)
    f[0] = Float(W); f[1] = Float(H); f[2] = 1; f[3] = t
    let i = 7 * 4 + 4 * 4 + 4   // resolution+time.. 32 bytes, channel_time 64, channel_resolution 64, mouse, date, sample_rate -> cursor
    _ = i
    let cursor = (32 + 64 + 64 + 16 + 16 + 16) / 4
    let pals = cursor + 16 + 8
    for (n, p) in pal.enumerated() { f[pals + n * 4] = Float(p >> 16) / 255; f[pals + n * 4 + 1] = Float(p >> 8 & 255) / 255; f[pals + n * 4 + 2] = Float(p & 255) / 255; f[pals + n * 4 + 3] = 1 }
    return dev.makeBuffer(bytes: f, length: f.count * 4, options: [.storageModeShared, .cpuCacheModeWriteCombined])!
}
var n = 0
func draw(_ v: Variant, _ pic: MTLTexture, _ u: MTLBuffer) -> (Double, MTLTexture) {
    let k = n % 3; n += 1
    var src = back[k], other = front[k]
    let cb = q.makeCommandBuffer()!
    func pass(_ to: MTLTexture, _ p: MTLRenderPipelineState, _ from: MTLTexture) {
        let d = MTLRenderPassDescriptor(); d.colorAttachments[0].texture = to; d.colorAttachments[0].loadAction = .clear; d.colorAttachments[0].storeAction = .store
        let e = cb.makeRenderCommandEncoder(descriptor: d)!; e.setRenderPipelineState(p); e.setFragmentBuffer(u, offset: 0, index: 1); e.setFragmentTexture(from, index: 0); e.setFragmentSamplerState(samp, index: 0)
        e.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 3); e.endEncoding()
    }
    pass(v.parts.isEmpty ? target[k] : src, copy, pic)
    for (i, p) in v.parts.enumerated() { pass(i == v.parts.count - 1 ? target[k] : other, p, src); swap(&src, &other) }
    cb.commit(); cb.waitUntilCompleted()
    return ((cb.gpuEndTime - cb.gpuStartTime) * 1000, target[k])
}
for s in scenes {
    let raw = try Data(contentsOf: URL(fileURLWithPath: "\(dir)/\(s).rgba")), pal = try JSONSerialization.jsonObject(with: Data(contentsOf: URL(fileURLWithPath: "\(dir)/\(s).json"))) as! [Int]
    let d = MTLTextureDescriptor.texture2DDescriptor(pixelFormat: .bgra8Unorm, width: W, height: H, mipmapped: false); d.storageMode = .shared
    let pic = dev.makeTexture(descriptor: d)!
    var b = [UInt8](raw); for i in stride(from: 0, to: b.count, by: 4) { b.swapAt(i, i + 2) }
    pic.replace(region: MTLRegionMake2D(0, 0, W, H), mipmapLevel: 0, withBytes: b, bytesPerRow: W * 4)
    let u = uniforms(pal, Float(ProcessInfo.processInfo.environment["ITIME"] ?? "100")!)
    if a[3] == "out" {
        for v in variants { let (_, t) = draw(v, pic, u); t.getBytes(&b, bytesPerRow: W * 4, from: MTLRegionMake2D(0, 0, W, H), mipmapLevel: 0); for i in stride(from: 0, to: b.count, by: 4) { b.swapAt(i, i + 2) }; try Data(b).write(to: URL(fileURLWithPath: "\(a[4])/\(s)-\(v.name).rgba")) }
        continue
    }
    var times = [[Double]](repeating: [], count: variants.count)
    for v in variants { for _ in 0..<3 { _ = draw(v, pic, u) } }
    for _ in 0..<Int(a[3])! { for (i, v) in variants.enumerated() { if let g = Double(a[4]), g > 0 { usleep(UInt32(g * 1000)) } else { _ = draw(v, pic, u) }; times[i].append(draw(v, pic, u).0) } }
    for (i, v) in variants.enumerated() { let t = times[i].sorted(); print(String(format: "%-8@ %-26@ min %6.3f  median %6.3f  p90 %6.3f ms", s as NSString, v.name as NSString, t[0], t[t.count / 2], t[t.count * 9 / 10])) }
}
