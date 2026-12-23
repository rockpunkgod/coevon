import Foundation

private func parts(_ ms: Int) -> DateComponents {
    var calendar = Calendar(identifier: .gregorian)
    calendar.timeZone = .current
    return calendar.dateComponents([.month, .day, .hour, .minute, .second], from: Date(timeIntervalSince1970: Double(ms) / 1000))
}
private func two(_ n: Int?) -> String { String(format: "%02d", n ?? 0) }

/// The time of day with seconds.
public func clock(_ ms: Int) -> String {
    let t = parts(ms)
    return "\(two(t.hour)):\(two(t.minute)):\(two(t.second))"
}

private let months = [
    "fr": "janvier février mars avril mai juin juillet août septembre octobre novembre décembre",
    "es": "enero febrero marzo abril mayo junio julio agosto septiembre octubre noviembre diciembre",
    "ru": "января февраля марта апреля мая июня июля августа сентября октября ноября декабря",
    "ar": "يناير فبراير مارس أبريل مايو يونيو يوليو أغسطس سبتمبر أكتوبر نوفمبر ديسمبر",
    "en": "January February March April May June July August September October November December",
].mapValues { $0.split(separator: " ").map(String.init) }

/// A moment as people write it: the day and month, then the time.
public func when(_ ms: Int) -> String {
    let t = parts(ms), day = t.day ?? 1, code = Words.current
    let time = "\(two(t.hour)):\(two(t.minute))"
    let month = (months[code] ?? months["en"]!)[(t.month ?? 1) - 1]
    switch code {
    case "zh-CN": return "\(t.month ?? 1)月\(day)日 \(time)"
    case "en": return "\(month) \(day) \(time)"
    case "es": return "\(day) de \(month) \(time)"
    default: return "\(day) \(month) \(time)"
    }
}

/// Milliseconds since 1970 of an ISO time.
public func moment(_ at: String) -> Int? {
    let b = Array(at.trimmingCharacters(in: .whitespacesAndNewlines).utf8)
    guard b.count >= 19 else { return nil }
    func number(_ from: Int, _ n: Int) -> Int? {
        guard from + n <= b.count, b[from..<from + n].allSatisfy({ (48...57).contains($0) }) else { return nil }
        return b[from..<from + n].reduce(0) { $0 * 10 + Int($1) - 48 }
    }
    guard let y = number(0, 4), let mo = number(5, 2), let d = number(8, 2), let h = number(11, 2), let mi = number(14, 2),
        let s = number(17, 2), b[4] == 45, b[7] == 45, (1...12).contains(mo), (1...31).contains(d), h < 24, mi < 60, s <= 60
    else { return nil }
    var i = 19, ms = 0
    if i < b.count, b[i] == 46 {
        i += 1
        var scale = 100
        while i < b.count, (48...57).contains(b[i]) {
            ms += (Int(b[i]) - 48) * scale
            scale /= 10
            i += 1
        }
    }
    var offset = 0
    if i < b.count, b[i] == 43 || b[i] == 45 {
        guard let oh = number(i + 1, 2), let om = number(i + 4, 2) else { return nil }
        offset = (oh * 60 + om) * (b[i] == 43 ? 1 : -1)
    } else if i < b.count, b[i] != 90, b[i] != 122 {
        return nil
    }
    // Days since 1970 of a day in the Gregorian calendar.
    let yy = mo <= 2 ? y - 1 : y, era = yy / 400, yoe = yy - era * 400
    let doy = (153 * (mo + (mo > 2 ? -3 : 9)) + 2) / 5 + d - 1
    let days = era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
    return (((days * 24 + h) * 60 + mi - offset) * 60 + s) * 1000 + ms
}

/// `1:02:03`, or `02:03` under an hour.
public func span(_ seconds: Int) -> String {
    let s = max(0, seconds)
    return s >= 3600 ? "\(s / 3600):\(two(s / 60 % 60)):\(two(s % 60))" : "\(two(s / 60)):\(two(s % 60))"
}
public func nowMs() -> Int { Int(Date().timeIntervalSince1970 * 1000) }

/// How large something is. Chinese stays in KB, as the Windows app does.
public func size(_ bytes: Int) -> String {
    let (by, unit) =
        bytes >= 1 << 20 && Words.current != "zh-CN" ? (1 << 20, "unit-mb") : bytes >= 1024 ? (1024, "unit-kb") : (1, "unit-byte")
    var n = String(format: "%.1f", Double(bytes) / Double(by))
    if n.hasSuffix(".0") { n.removeLast(2) }
    if ["fr", "es", "ru"].contains(Words.current) { n = n.replacingOccurrences(of: ".", with: ",") }
    return "\(n) \(tr(unit))"
}
