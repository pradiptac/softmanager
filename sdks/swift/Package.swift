// swift-tools-version:5.9
import PackageDescription

let package = Package(
    name: "Softmanager",
    platforms: [
        .iOS(.v15),
        .macOS(.v12),
    ],
    products: [
        .library(name: "Softmanager", targets: ["Softmanager"]),
    ],
    targets: [
        .target(name: "Softmanager"),
        .testTarget(
            name: "SoftmanagerTests",
            dependencies: ["Softmanager"],
            resources: [.copy("Fixtures")]
        ),
    ]
)
