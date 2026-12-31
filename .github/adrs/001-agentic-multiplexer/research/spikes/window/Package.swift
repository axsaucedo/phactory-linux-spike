// swift-tools-version:6.0
// Window spike: the smallest native Mac client, SwiftTerm route.
import PackageDescription

let package = Package(
    name: "RoostWindow",
    platforms: [.macOS(.v14)],
    dependencies: [
        // Pinned to the commit read during the spike (2026-12-17).
        .package(url: "https://github.com/migueldeicaza/SwiftTerm", revision: "020dfc4d514a93984201dc42895dc89646169dfd"),
    ],
    targets: [
        .executableTarget(
            name: "RoostWindow",
            dependencies: [.product(name: "SwiftTerm", package: "SwiftTerm")],
            swiftSettings: [.swiftLanguageMode(.v5)]
        ),
    ]
)
