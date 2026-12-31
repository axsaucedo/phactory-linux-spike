// swift-tools-version:6.0
// Route B of the window spike: libghostty-vt for state, our own AppKit view for drawing.
import PackageDescription

let package = Package(
    name: "VtWindow",
    platforms: [.macOS(.v14)],
    targets: [
        .binaryTarget(name: "GhosttyVt", path: "vendor/ghostty-vt.xcframework"),
        .target(name: "VtGlue", dependencies: ["GhosttyVt"]),
        .executableTarget(name: "VtWindow", dependencies: ["VtGlue"], swiftSettings: [.swiftLanguageMode(.v5)]),
    ]
)
