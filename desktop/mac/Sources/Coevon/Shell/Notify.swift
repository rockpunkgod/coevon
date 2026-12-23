// What waits for the person, said by the system while they are in another program.

import AppKit
import UserNotifications

@MainActor enum Notify {
    private final class Listener: NSObject, UNUserNotificationCenterDelegate {
        func userNotificationCenter(
            _ center: UNUserNotificationCenter, didReceive response: UNNotificationResponse, withCompletionHandler done: @escaping () -> Void
        ) {
            later {
                guard let a = App.shared else { return }
                a.comeForward()
                a.chrome.showDecisions()
            }
            done()
        }
    }
    private static let listener = Listener()
    private static let id = "decisions"

    /// There is a center only for a program that is an app; one started from a build folder has none.
    private static var center: UNUserNotificationCenter? { Bundle.main.bundleIdentifier == nil ? nil : .current() }
    /// Set before the program has finished starting, so an answer that started it is heard.
    static func listen() { center?.delegate = listener }

    static func show(_ title: String, _ body: String) {
        guard let c = center else { return }
        let content = UNMutableNotificationContent()
        content.title = title
        content.body = body
        // Asked for when there is first something to say, not when the program starts.
        c.requestAuthorization(options: [.alert, .sound]) { yes, _ in
            if yes { c.add(UNNotificationRequest(identifier: id, content: content, trigger: nil)) }
        }
    }
    static func withdraw() { center?.removeDeliveredNotifications(withIdentifiers: [id]) }
    /// How much waits, on the program's picture in the Dock.
    static func badge(_ n: Int) { NSApplication.shared.dockTile.badgeLabel = n > 0 ? String(n) : nil }
}
