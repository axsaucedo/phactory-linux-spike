// swift-tools-version:6.0
// Round 3: a native Mac window as a viewer of the amux daemon (SwiftTerm).
import PackageDescription

let package = Package(
    name: "RoostClient",
    platforms: [.macOS(.v14)],
    dependencies: [
        // Pinned to the commit read during the spike (2026-12-17).
        .package(url: "https://github.com/migueldeicaza/SwiftTerm", revision: "020dfc4d514a93984201dc42895dc89646169dfd"),
    ],
    targets: [
        .executableTarget(
            name: "RoostClient",
            dependencies: [.product(name: "SwiftTerm", package: "SwiftTerm")],
            swiftSettings: [.swiftLanguageMode(.v5)]
        ),
    ]
)
