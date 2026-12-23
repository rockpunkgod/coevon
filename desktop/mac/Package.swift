// swift-tools-version:5.9
import PackageDescription

let package = Package(
    name: "Coevon",
    platforms: [.macOS(.v12)],
    targets: [
        // What needs no window: the map, the words, how the graph is laid out and drawn. Its tests also run on Linux.
        .target(name: "CoevonCore"),
        .testTarget(name: "CoevonCoreTests", dependencies: ["CoevonCore"]),
    ]
)
#if os(macOS)
package.products = [.executable(name: "coevon-desktop", targets: ["Coevon"])]
package.targets.append(.executableTarget(name: "Coevon", dependencies: ["CoevonCore"]))
#endif
