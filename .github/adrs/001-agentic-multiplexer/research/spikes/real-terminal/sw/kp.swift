// kp: post key events to one process, and focus helpers.
// kp front                      -> pid and name of the frontmost app
// kp activate <pid>             -> bring that app forward
// kp post <pid> <spec>...       -> spec: ret, shift+ret, ctrl+opt+b, f3, text:hello, sleep:100
import AppKit
import CoreGraphics
let codes: [String: CGKeyCode] = ["a":0,"s":1,"d":2,"f":3,"h":4,"g":5,"z":6,"x":7,"c":8,"v":9,"b":11,"q":12,"w":13,"e":14,"r":15,"y":16,"t":17,"1":18,"2":19,"3":20,"4":21,"6":22,"5":23,"=":24,"9":25,"7":26,"-":27,"8":28,"0":29,"]":30,"o":31,"u":32,"[":33,"i":34,"p":35,"l":37,"j":38,"'":39,"k":40,";":41,"\\":42,",":43,"/":44,"n":45,"m":46,".":47,"`":50,
 "ret":36,"tab":48," ":49,"space":49,"bs":51,"esc":53,"left":123,"right":124,"down":125,"up":126,"home":115,"end":119,"pgup":116,"pgdn":121,"del":117,
 "f1":122,"f2":120,"f3":99,"f4":118,"f5":96,"f6":97,"f7":98,"f8":100,"f9":101,"f10":109,"f11":103,"f12":111]
let a = CommandLine.arguments
let stamp = ProcessInfo.processInfo.environment["KP_TS"] != nil
func post(_ pid: pid_t, _ e: CGEvent) {
  if stamp && e.type == .keyDown { print(String(format: "%.6f", Date().timeIntervalSince1970)); fflush(stdout) }
  e.postToPid(pid); usleep(8000)
}
switch a[1] {
case "front":
  let f = NSWorkspace.shared.frontmostApplication!; print(f.processIdentifier, f.localizedName ?? "")
case "activate":
  NSRunningApplication(processIdentifier: pid_t(a[2])!)?.activate(options: [])
  usleep(200000)
case "post":
  let pid = pid_t(a[2])!
  let src = CGEventSource(stateID: .privateState)
  // start from no modifiers held, whatever the app believed before
  let z = CGEvent(keyboardEventSource: src, virtualKey: 56, keyDown: false)!; z.type = .flagsChanged; z.flags = []; post(pid, z)
  for spec in a.dropFirst(3) {
    if spec.hasPrefix("scroll:") { // scroll:<x>,<y>,<lines> at a screen point (negative lines = down)
      let v = spec.dropFirst(7).split(separator: ",").map { Int32($0)! }
      let e = CGEvent(scrollWheelEvent2Source: src, units: .line, wheelCount: 1, wheel1: v[2], wheel2: 0, wheel3: 0)!
      e.location = CGPoint(x: Double(v[0]), y: Double(v[1])); e.flags = []
      post(pid, e); continue
    }
    if spec.hasPrefix("sleep:") { usleep(UInt32(spec.dropFirst(6))! * 1000); continue }
    if spec.hasPrefix("text:") {
      for ch in spec.dropFirst(5).utf16 {
        let str = String(utf16CodeUnits: [ch], count: 1)
        let shifted = ["#": "3", "|": "\\", "~": "`", "!": "1"]
        if let kc = codes[str.lowercased()] ?? shifted[str].flatMap({ codes[$0] }), str.count == 1 {
          let up = str != str.lowercased() || shifted[str] != nil
          let fl: CGEventFlags = up ? .maskShift : []
          let d = CGEvent(keyboardEventSource: src, virtualKey: kc, keyDown: true)!; d.flags = fl; post(pid, d)
          let u = CGEvent(keyboardEventSource: src, virtualKey: kc, keyDown: false)!; u.flags = fl; post(pid, u)
          continue
        }
        var c = ch
        let d = CGEvent(keyboardEventSource: src, virtualKey: 0, keyDown: true)!; d.flags = []; d.keyboardSetUnicodeString(stringLength: 1, unicodeString: &c); post(pid, d)
        let u = CGEvent(keyboardEventSource: src, virtualKey: 0, keyDown: false)!; u.flags = []; u.keyboardSetUnicodeString(stringLength: 1, unicodeString: &c); post(pid, u)
      }
      continue
    }
    var parts = spec.split(separator: "+").map(String.init)
    let key = parts.removeLast()
    var fl: CGEventFlags = []
    for m in parts { switch m { case "shift": fl.insert(.maskShift); case "ctrl": fl.insert(.maskControl); case "opt": fl.insert(.maskAlternate); case "cmd": fl.insert(.maskCommand); default: break } }
    if ["left","right","up","down","home","end","pgup","pgdn","del"].contains(key) || key.hasPrefix("f") && key.count > 1 { fl.insert(.maskSecondaryFn) }
    guard let kc = codes[key] else { FileHandle.standardError.write("unknown \(key)\n".data(using: .utf8)!); continue }
    // Press the modifier keys first (flagsChanged), like a real keyboard:
    // iTerm2 tracks modifiers from these events, not only from the flags.
    let mods: [(String, CGKeyCode, CGEventFlags)] = [("cmd",55,.maskCommand),("shift",56,.maskShift),("opt",58,.maskAlternate),("ctrl",59,.maskControl)]
    var held: CGEventFlags = []
    for (n, mk, mf) in mods where parts.contains(n) {
      held.insert(mf); let e = CGEvent(keyboardEventSource: src, virtualKey: mk, keyDown: true)!; e.type = .flagsChanged; e.flags = held; post(pid, e)
    }
    let d = CGEvent(keyboardEventSource: src, virtualKey: kc, keyDown: true)!; d.flags = fl; post(pid, d)
    let u = CGEvent(keyboardEventSource: src, virtualKey: kc, keyDown: false)!; u.flags = fl; post(pid, u)
    for (n, mk, mf) in mods.reversed() where parts.contains(n) {
      held.remove(mf); let e = CGEvent(keyboardEventSource: src, virtualKey: mk, keyDown: false)!; e.type = .flagsChanged; e.flags = held; post(pid, e)
    }
  }
default: break
}
