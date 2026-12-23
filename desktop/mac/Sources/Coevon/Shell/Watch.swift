// Told by the system when something in a folder changes, however deep.

import CoreServices
import Foundation

final class Watch {
    private var stream: FSEventStreamRef?
    private let act: @MainActor () -> Void

    init?(_ folder: String, _ act: @escaping @MainActor () -> Void) {
        self.act = act
        var context = FSEventStreamContext()
        // The stream is ended before this goes, so it may point here without keeping it.
        context.info = Unmanaged.passUnretained(self).toOpaque()
        let heard: FSEventStreamCallback = { _, info, _, _, _, _ in
            guard let info else { return }
            later(Unmanaged<Watch>.fromOpaque(info).takeUnretainedValue().act)
        }
        stream = FSEventStreamCreate(
            nil, heard, &context, [folder] as CFArray, FSEventStreamEventId(kFSEventStreamEventIdSinceNow), 0.2, 0)
        guard let stream else { return nil }
        FSEventStreamSetDispatchQueue(stream, .main)
        guard FSEventStreamStart(stream) else { return nil }
    }
    deinit {
        guard let stream else { return }
        FSEventStreamStop(stream)
        FSEventStreamInvalidate(stream)
        FSEventStreamRelease(stream)
    }
}
