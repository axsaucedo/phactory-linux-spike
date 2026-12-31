// swift-tools-version:6.0
// Probe: does the prebuilt full libghostty (Metal renderer) embed in a SwiftPM
// app on this machine, and can a surface show a daemon pane?
import PackageDescription

let package = Package(
    name: "GhosttyProbe",
    platforms: [.macOS(.v14)],
    targets: [
        .binaryTarget(name: "libghostty", path: "GhosttyKit.xcframework"),
        .executableTarget(
            name: "GhosttyProbe",
            dependencies: ["libghostty"],
            swiftSettings: [.swiftLanguageMode(.v5)],
            linkerSettings: [
                .linkedLibrary("c++"),
                .linkedFramework("Metal"), .linkedFramework("QuartzCore"), .linkedFramework("IOSurface"),
                .linkedFramework("UniformTypeIdentifiers"), .linkedFramework("Carbon"), .linkedFramework("CoreText"),
            ]
        ),
    ]
)
