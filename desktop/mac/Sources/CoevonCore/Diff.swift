import Foundation

/// `git diff` as rows a person reads: files and places as captions, without the lines meant for `git apply`.
public enum DiffRow: Equatable {
    /// A file's path, what happened to it, and the name it had before.
    case file(path: String, note: String, was: String?)
    /// Something said about what follows, and the function the place is in.
    case caption(String, String)
    case added(String)
    case removed(String)
    case plain(String)

    public static let page = 300

    /// The line in the new file where a part starts, and what stands after it.
    private static func part(_ line: Substring) -> (String, String)? {
        guard line.hasPrefix("@@ -"), let end = line.range(of: " @@"), let plus = line.range(of: " +"), plus.upperBound <= end.lowerBound
        else { return nil }
        let start = line[plus.upperBound..<end.lowerBound].prefix { $0 != "," }
        guard start.allSatisfy({ $0.isASCII && $0.isNumber }) else { return nil }
        return (String(start), line[end.upperBound...].trimmingCharacters(in: .whitespaces))
    }

    public static func rows(_ diff: String) -> [DiffRow] {
        func trimmed(_ s: String) -> String { s.trimmingCharacters(in: .whitespacesAndNewlines) }
        let heads = [
            trimmed(tr("tv-every-change-since-dispatch", ["from_utf8_lossy": ""])), trimmed(tr("tv-changes-when-phase-delivered", ["body": ""])),
        ]
        let external = trimmed(tr("tv-candidate-changes-external-map"))
        var rows: [DiffRow] = [], header = false
        var diff = diff.replacingOccurrences(of: "\r\n", with: "\n")
        while diff.hasSuffix("\n") { diff.removeLast() }
        for line in diff.split(separator: "\n", omittingEmptySubsequences: false) {
            if rows.isEmpty && heads.contains(String(line)) || line == external {
                rows.append(.caption(String(line), ""))
            } else if line.hasPrefix("diff --git ") {
                if !rows.isEmpty { rows.append(.plain("")) }
                let names = line.dropFirst(11)
                let path = names.range(of: " b/", options: .backwards).map { names[$0.upperBound...] } ?? names
                rows.append(.file(path: String(path), note: "", was: nil))
                header = true
            } else if line.hasPrefix("@@") {
                header = false
                rows.append(part(line).map { .caption(tr("diff-from-line", ["value": $0.0]), $0.1) } ?? .plain(String(line)))
            } else if header {
                if line.hasPrefix("Binary files") {
                    rows.append(.caption(tr("diff-binary-file-content-not"), ""))
                } else if case .file(let path, let note, let was) = rows.last {
                    if line.hasPrefix("new file mode") {
                        rows[rows.count - 1] = .file(path: path, note: note + tr("diff-new-file"), was: was)
                    } else if line.hasPrefix("deleted file mode") {
                        rows[rows.count - 1] = .file(path: path, note: note + tr("diff-deleted"), was: was)
                    } else if line.hasPrefix("rename from ") {
                        rows[rows.count - 1] = .file(path: path, note: note, was: String(line.dropFirst(12)))
                    }
                }
            } else {
                rows.append(line.hasPrefix("+") ? .added(String(line)) : line.hasPrefix("-") ? .removed(String(line)) : .plain(String(line)))
            }
        }
        return rows
    }
}
