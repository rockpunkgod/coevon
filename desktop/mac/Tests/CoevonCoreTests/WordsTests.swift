import XCTest

@testable import CoevonCore

final class WordsTests: XCTestCase {
    func testKeysAreNamedAsOnAMac() {
        for (written, said) in [
            ("复制勾选的条目（Ctrl+Shift+C）", "复制勾选的条目（⇧⌘C）"), ("Ctrl+Shift+1 … 9", "⌥⌘1 … 9"), ("Ctrl+Z / Ctrl+Y", "⌘Z / ⇧⌘Z"),
            ("Alt+3", "⌥3"), ("Hold Shift and click", "Hold Shift and click"),
        ] { XCTAssertEqual(Words.macKeys(written), said) }
    }
}
