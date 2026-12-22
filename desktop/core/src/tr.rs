//! The window's words in the person's language: the same Fluent files as the background service. A word missing in a
//! language falls back to English, then Chinese, then to its id, so nothing is ever blank.

use chrono::{DateTime, Datelike, Local};
use fluent_bundle::{FluentArgs, FluentBundle, FluentResource};
use std::cell::RefCell;
use std::collections::HashMap;

/// The six official languages of the United Nations, in the UN's order, each named in itself.
pub const LANGUAGES: [(&str, &str); 6] = [
    ("ar", "العربية"),
    ("zh-CN", "中文"),
    ("en", "English"),
    ("fr", "Français"),
    ("ru", "Русский"),
    ("es", "Español"),
];

fn source(code: &str) -> &'static str {
    match code {
        "ar" => include_str!("../../../assets/i18n/ar.ftl"),
        "en" => include_str!("../../../assets/i18n/en.ftl"),
        "fr" => include_str!("../../../assets/i18n/fr.ftl"),
        "ru" => include_str!("../../../assets/i18n/ru.ftl"),
        "es" => include_str!("../../../assets/i18n/es.ftl"),
        _ => include_str!("../../../assets/i18n/zh-CN.ftl"),
    }
}

/// Words that name something only Windows has are said for this system instead.
fn here(id: &str) -> &str {
    let mac = cfg!(target_os = "macos");
    match id {
        "menu-reveal" if mac => "menu-reveal-finder",
        "menu-reveal" => "menu-reveal-files",
        "tasks-open-in-file-explorer" if mac => "tasks-open-in-finder",
        "tasks-open-in-file-explorer" => "tasks-open-in-files",
        "tasks-tests-can-only-run" => "tasks-tests-can-only-run-unix",
        // Claude Proxy Guard exists only for Windows.
        "mapdata-claude-code-sends-list" => "mapdata-claude-code-sends-list-unix",
        "mapdata-claude-code-sends-plan" => "mapdata-claude-code-sends-plan-unix",
        "mapdata-gemini-agy-sends-list" => "mapdata-gemini-agy-sends-list-unix",
        "mapdata-gemini-agy-sends-plan" => "mapdata-gemini-agy-sends-plan-unix",
        "engine-installation-incomplete-archmap-exe" => "engine-installation-incomplete-unix",
        "host-installation-incomplete-archmap-host" => "host-installation-incomplete-unix",
        _ => id,
    }
}

thread_local! {
    static CURRENT: RefCell<&'static str> = const { RefCell::new("zh-CN") };
    static CHOICE: RefCell<String> = const { RefCell::new(String::new()) };
    static SYSTEM: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static BUNDLES: RefCell<HashMap<&'static str, FluentBundle<FluentResource>>> = RefCell::new(HashMap::new());
}

pub fn current() -> &'static str {
    CURRENT.with(|c| *c.borrow())
}

/// What the person chose: a language, or "" to follow the system.
pub fn choice() -> String {
    CHOICE.with(|c| c.borrow().clone())
}

pub fn choose(code: &str) {
    let known = LANGUAGES.iter().find(|l| l.0 == code).map(|l| l.0);
    CHOICE.with(|c| *c.borrow_mut() = known.unwrap_or("").into());
    set(known.unwrap_or_else(of_system));
}

/// The first language the person's system prefers that this program speaks.
fn of_system() -> &'static str {
    let names = SYSTEM.with(|s| s.borrow().clone());
    for name in names {
        let two = name.split(['_', '-', '.']).next().unwrap_or("").to_owned();
        if let Some(l) = LANGUAGES
            .iter()
            .find(|l| l.0.split('-').next() == Some(two.as_str()))
        {
            return l.0;
        }
    }
    "en"
}
/// The languages the system prefers, best first, as the system names them.
pub fn system(names: Vec<String>) {
    SYSTEM.with(|s| *s.borrow_mut() = names);
}

pub fn set(code: &str) {
    if let Some(l) = LANGUAGES.iter().find(|l| l.0 == code) {
        CURRENT.with(|c| *c.borrow_mut() = l.0);
    }
}

/// The line a change order gets when the interface isn't in Chinese: the order is written for an agent in Chinese, and asks
/// it to reply, and to name things on the map, in the person's language.
pub fn reply_line() -> String {
    let name = match current() {
        "en" => "英语（English）",
        "fr" => "法语（Français）",
        "es" => "西班牙语（Español）",
        "ru" => "俄语（Русский）",
        "ar" => "阿拉伯语（العربية）",
        _ => return String::new(),
    };
    format!(
        "\n【回复语言】用{name}写你的回复、方案、交付单和退回单；写进地图的名字和说明也用{name}。代码、文件名和命令保持原样。"
    )
}

/// Keys as a Mac names them. The command key does there what Ctrl does elsewhere.
pub fn mac_keys(words: String) -> String {
    if !["Ctrl", "Alt+", "Shift+", "Maj+", "Mayús+"]
        .iter()
        .any(|k| words.contains(k))
    {
        return words;
    }
    const KEYS: [(&str, &str); 14] = [
        // With Shift and a digit the system takes pictures of the screen.
        ("Ctrl+Shift+1", "⌥⌘1"),
        ("Ctrl+Maj+1", "⌥⌘1"),
        ("Ctrl+Mayús+1", "⌥⌘1"),
        ("Ctrl+Shift+", "⇧⌘"),
        ("Ctrl+Maj+", "⇧⌘"),
        ("Ctrl+Mayús+", "⇧⌘"),
        ("Ctrl+Y", "⇧⌘Z"),
        ("Ctrl+Enter", "⌘↩"),
        ("Ctrl+", "⌘"),
        ("Ctrl", "⌘"),
        ("Alt+", "⌥"),
        ("Shift+", "⇧"),
        ("Maj+", "⇧"),
        ("Mayús+", "⇧"),
    ];
    KEYS.iter().fold(words, |w, (from, to)| w.replace(from, to))
}

pub fn say(id: &str, args: Option<&FluentArgs>) -> String {
    let id = here(id);
    let now = current();
    for code in [now, "en", "zh-CN"] {
        if code == "en" && now == "zh-CN" {
            continue;
        }
        let said = BUNDLES.with(|all| {
            let mut all = all.borrow_mut();
            let bundle = all.entry(code).or_insert_with(|| {
                let mut bundle = FluentBundle::new(vec![code.parse().unwrap_or_default()]);
                bundle.set_use_isolating(false);
                // A broken entry is left out and the rest still says its words; the background service's tests name it.
                let resource = FluentResource::try_new(source(code).to_owned())
                    .unwrap_or_else(|(kept, _)| kept);
                bundle.add_resource_overriding(resource);
                bundle
            });
            let pattern = bundle.get_message(id)?.value()?;
            Some(
                bundle
                    .format_pattern(pattern, args, &mut Vec::new())
                    .into_owned(),
            )
        });
        if let Some(said) = said {
            return if cfg!(target_os = "macos") {
                mac_keys(said)
            } else {
                said
            };
        }
    }
    id.to_owned()
}

/// `tr!("id")`, or `tr!("id", name = value, …)`: numbers pick the plural form, anything else is put in as text.
#[macro_export]
macro_rules! tr {
    ($id:expr) => { $crate::tr::say(&$id, None) };
    ($id:expr, $($name:ident = $value:expr),+ $(,)?) => {{
        let mut args = $crate::fluent_bundle::FluentArgs::new();
        $(args.set(stringify!($name), $value);)+
        $crate::tr::say(&$id, Some(&args))
    }};
}

/// The project's own words inside a sentence of ours, kept apart in Arabic so each reads in its own direction.
pub fn data(value: &str) -> String {
    if current() == "ar" && !value.is_empty() {
        format!("\u{2068}{value}\u{2069}")
    } else {
        value.to_owned()
    }
}

pub fn joined<I: IntoIterator<Item = S>, S: AsRef<str>>(items: I) -> String {
    items
        .into_iter()
        .map(|s| s.as_ref().to_owned())
        .collect::<Vec<_>>()
        .join(&tr!("list-sep"))
}

fn local(ms: i64) -> Option<DateTime<Local>> {
    DateTime::from_timestamp_millis(ms).map(|t| t.with_timezone(&Local))
}

/// The time of day with seconds.
pub fn clock(ms: i64) -> String {
    local(ms)
        .map(|t| t.format("%H:%M:%S").to_string())
        .unwrap_or_default()
}

fn month(n: u32) -> &'static str {
    let names = match current() {
        "fr" => [
            "janvier",
            "février",
            "mars",
            "avril",
            "mai",
            "juin",
            "juillet",
            "août",
            "septembre",
            "octobre",
            "novembre",
            "décembre",
        ],
        "es" => [
            "enero",
            "febrero",
            "marzo",
            "abril",
            "mayo",
            "junio",
            "julio",
            "agosto",
            "septiembre",
            "octubre",
            "noviembre",
            "diciembre",
        ],
        "ru" => [
            "января",
            "февраля",
            "марта",
            "апреля",
            "мая",
            "июня",
            "июля",
            "августа",
            "сентября",
            "октября",
            "ноября",
            "декабря",
        ],
        "ar" => [
            "يناير",
            "فبراير",
            "مارس",
            "أبريل",
            "مايو",
            "يونيو",
            "يوليو",
            "أغسطس",
            "سبتمبر",
            "أكتوبر",
            "نوفمبر",
            "ديسمبر",
        ],
        _ => [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ],
    };
    names[n.clamp(1, 12) as usize - 1]
}

/// A moment as people write it: the day and month, then the time.
pub fn when(ms: i64) -> String {
    let Some(t) = local(ms) else {
        return String::new();
    };
    let time = t.format("%H:%M");
    match current() {
        "zh-CN" => format!("{}月{}日 {time}", t.month(), t.day()),
        "en" => format!("{} {} {time}", month(t.month()), t.day()),
        "es" => format!("{} de {} {time}", t.day(), month(t.month())),
        _ => format!("{} {} {time}", t.day(), month(t.month())),
    }
}

/// Milliseconds since 1970 of an ISO time.
pub fn moment(at: &str) -> Option<i64> {
    let at = at.trim();
    DateTime::parse_from_rfc3339(at)
        .map(|t| t.timestamp_millis())
        .ok()
        .or_else(|| {
            chrono::NaiveDateTime::parse_from_str(at, "%Y-%m-%dT%H:%M:%S%.f")
                .ok()
                .map(|t| t.and_utc().timestamp_millis())
        })
}

/// `1:02:03`, or `02:03` under an hour.
pub fn span(seconds: i64) -> String {
    let s = seconds.max(0);
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{:02}:{:02}", s / 60, s % 60)
    }
}

pub fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

/// How large something is. Chinese stays in KB, as the Windows app does.
pub fn size(bytes: i64) -> String {
    let (by, unit) = match bytes {
        b if b >= 1024 * 1024 && current() != "zh-CN" => (1024 * 1024, "unit-mb"),
        b if b >= 1024 => (1024, "unit-kb"),
        _ => (1, "unit-byte"),
    };
    let n = format!("{:.1}", bytes as f64 / by as f64);
    let n = n.strip_suffix(".0").unwrap_or(&n);
    let n = if matches!(current(), "fr" | "es" | "ru") {
        n.replace('.', ",")
    } else {
        n.to_owned()
    };
    format!("{n} {}", tr!(unit))
}

#[cfg(test)]
mod tests {
    #[test]
    fn keys_are_named_as_on_a_mac() {
        let say = |w: &str| super::mac_keys(w.into());
        assert_eq!(
            say("复制勾选的条目（Ctrl+Shift+C）"),
            "复制勾选的条目（⇧⌘C）"
        );
        assert_eq!(say("Ctrl+Shift+1 … 9"), "⌥⌘1 … 9");
        assert_eq!(say("Ctrl+Z / Ctrl+Y"), "⌘Z / ⇧⌘Z");
        assert_eq!(say("Alt+3"), "⌥3");
        assert_eq!(say("Hold Shift and click"), "Hold Shift and click");
    }
}
