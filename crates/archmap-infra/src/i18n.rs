//! The background service's words in the person's language. The same Fluent files as the window (`assets/i18n/`, one
//! per language, Chinese the original), built into the program, so both say the same things the same way. Plural forms
//! follow each language's CLDR rules (`fluent-bundle`, Mozilla's Fluent). A word missing in a language falls back to
//! English, then Chinese, then to its id, so nothing is ever blank.
use fluent_bundle::{concurrent::FluentBundle, FluentArgs, FluentResource, FluentValue};
use std::{
    collections::HashMap,
    sync::{LazyLock, OnceLock, RwLock},
};
use unic_langid::LanguageIdentifier;

/// The languages there are (the six official languages of the United Nations), with their files, Chinese first (the
/// original).
pub const LANGUAGES: [(&str, &str); 6] = [
    ("zh-CN", include_str!("../../../assets/i18n/zh-CN.ftl")),
    ("en", include_str!("../../../assets/i18n/en.ftl")),
    ("ar", include_str!("../../../assets/i18n/ar.ftl")),
    ("fr", include_str!("../../../assets/i18n/fr.ftl")),
    ("ru", include_str!("../../../assets/i18n/ru.ftl")),
    ("es", include_str!("../../../assets/i18n/es.ftl")),
];

// Most CLI invocations produce no translated errors. A request for one
// language should not parse every other translation on startup either.
fn bundle(code: &str) -> Option<&'static FluentBundle<FluentResource>> {
    type Slot = OnceLock<Option<FluentBundle<FluentResource>>>;
    static BUNDLES: [Slot; LANGUAGES.len()] = [const { Slot::new() }; LANGUAGES.len()];
    let i = LANGUAGES.iter().position(|(key, _)| *key == code)?;
    BUNDLES[i]
        .get_or_init(|| {
            let (language, text) = LANGUAGES[i];
            let id: LanguageIdentifier = language.parse().ok()?;
            let mut bundle = FluentBundle::new_concurrent(vec![id]);
            bundle.set_use_isolating(false);
            let resource = FluentResource::try_new(text.to_owned()).unwrap_or_else(|(r, _)| r);
            bundle.add_resource(resource).ok()?;
            Some(bundle)
        })
        .as_ref()
}

static CURRENT: RwLock<&'static str> = RwLock::new("zh-CN");

/// Says words in this language from now on; an unknown one leaves the language as it was. Returns whether it is known.
pub fn set(code: &str) -> bool {
    let Some((known, _)) = LANGUAGES.iter().find(|(c, _)| *c == code) else {
        return false;
    };
    if let Ok(mut current) = CURRENT.write() {
        *current = known;
    }
    true
}

pub fn current() -> &'static str {
    CURRENT.read().map_or("zh-CN", |c| *c)
}

/// The words for an id, in the current language, with the arguments put in.
pub fn tr(id: &str, args: &[(&str, FluentValue)]) -> String {
    tr_in(current(), id, args)
}

/// The words for an id, in the current language, with each argument put in as it displays. One that reads as a plain
/// number (no leading zeros, no exponent) is a number, so it picks the plural form.
pub fn say(id: &str, args: &[(&str, &dyn std::fmt::Display)]) -> String {
    let texts: Vec<String> = args.iter().map(|(_, value)| value.to_string()).collect();
    let values: Vec<(&str, FluentValue)> = args
        .iter()
        .zip(&texts)
        .map(|((name, _), text)| {
            let value = if plain_number(text) {
                FluentValue::try_number(text)
            } else {
                FluentValue::from(text.as_str())
            };
            (*name, value)
        })
        .collect();
    tr(id, &values)
}

fn plain_number(text: &str) -> bool {
    let digits = text.strip_prefix('-').unwrap_or(text);
    let (whole, part) = digits.split_once('.').unwrap_or((digits, "0"));
    !whole.is_empty()
        && whole.chars().all(|c| c.is_ascii_digit())
        && (whole == "0" || !whole.starts_with('0'))
        && !part.is_empty()
        && part.chars().all(|c| c.is_ascii_digit())
}

/// The words for an id in a named language.
pub fn tr_in(code: &str, id: &str, args: &[(&str, FluentValue)]) -> String {
    let mut fluent = FluentArgs::new();
    for (name, value) in args {
        fluent.set(*name, value.clone());
    }
    for code in [code, "en", "zh-CN"] {
        let Some(bundle) = bundle(code) else {
            continue;
        };
        let Some(pattern) = bundle.get_message(id).and_then(|m| m.value()) else {
            continue;
        };
        let mut errors = Vec::new();
        return bundle
            .format_pattern(pattern, Some(&fluent), &mut errors)
            .into_owned();
    }
    id.to_owned()
}

/// What the person reads in, named for an agent: prompts and orders are written in Chinese, so the name is too.
fn language_for_agents(code: &str) -> Option<&'static str> {
    match code {
        "en" => Some("英语（English）"),
        "fr" => Some("法语（Français）"),
        "es" => Some("西班牙语（Español）"),
        "ru" => Some("俄语（Русский）"),
        "ar" => Some("阿拉伯语（العربية）"),
        _ => None,
    }
}

/// The one line a prompt or an order gets when the interface isn't in Chinese: the agent replies in the person's
/// language, and writes the map's new names and descriptions in it. Empty in Chinese.
pub fn reply_line() -> String {
    language_for_agents(current()).map_or_else(String::new, |name| {
        format!(
            "\n\n【回复语言】用{name}写你的回复、方案、交付单和退回单；写进地图的名字和说明也用{name}。代码、文件名和命令保持原样。"
        )
    })
}

/// A prompt with the reply line added, when the interface isn't in Chinese.
pub fn with_reply_language(prompt: &str) -> std::borrow::Cow<'_, str> {
    let line = reply_line();
    if line.is_empty() {
        prompt.into()
    } else {
        format!("{prompt}{line}").into()
    }
}

/// A built-in role (assets/team.json) with its name and duty in the current language, for the window to show. A project
/// that renames a role, or writes its own duty, keeps its own words; agents and the command line keep the original.
pub fn role_shown(role: &mut serde_json::Value) {
    static BUILT_IN: LazyLock<serde_json::Value> = LazyLock::new(|| {
        serde_json::from_str(include_str!("../../../assets/team.json")).unwrap_or_default()
    });
    if current() == "zh-CN" {
        return;
    }
    let Some(id) = role["id"].as_str().map(str::to_owned) else {
        return;
    };
    // Common project profiles also use separate front-end and design roles. Preserve renamed roles.
    match (id.as_str(), role["label"].as_str()) {
        ("frontend", Some("前端")) => role["label"] = tr("role-name-frontend", &[]).into(),
        ("design", Some("设计")) => role["label"] = tr("role-name-design", &[]).into(),
        _ => {}
    }
    let Some(base) = BUILT_IN["roles"]
        .as_array()
        .and_then(|roles| roles.iter().find(|r| r["id"] == id.as_str()))
    else {
        return;
    };
    for (field, word) in [("label", "team-role-"), ("duty", "team-duty-")] {
        let word = format!("{word}{id}");
        let said = tr(&word, &[]);
        if role[field] == base[field] && said != word {
            role[field] = said.into();
        }
    }
}

/// The original (Chinese) words for a whole message said in the current language, for code that sorts what it said by
/// the original's words; anything that isn't such a message comes back as it is.
pub fn original(text: &str) -> String {
    original_in(current(), text)
}

fn original_in(code: &'static str, text: &str) -> String {
    if code == "zh-CN" {
        return text.to_owned();
    }
    static REVERSE: LazyLock<RwLock<HashMap<&'static str, HashMap<String, String>>>> =
        LazyLock::new(|| RwLock::new(HashMap::new()));
    if let Some(found) = REVERSE
        .read()
        .ok()
        .and_then(|r| r.get(code).map(|m| m.get(text).cloned()))
    {
        return found.unwrap_or_else(|| text.to_owned());
    }
    let table: HashMap<String, String> = ids()
        .into_iter()
        .map(|id| (tr_in(code, &id, &[]), tr_in("zh-CN", &id, &[])))
        .collect();
    let found = table.get(text).cloned();
    if let Ok(mut r) = REVERSE.write() {
        r.insert(code, table);
    }
    found.unwrap_or_else(|| text.to_owned())
}

/// Every id the original (Chinese) file has, for checking the other languages have them too.
pub fn ids() -> Vec<String> {
    let (_, text) = LANGUAGES[0];
    text.lines()
        .filter_map(|l| l.split_once(" = ").map(|(id, _)| id.trim()))
        .filter(|id| !id.is_empty() && !id.starts_with('#') && !id.starts_with(' '))
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_file_reads_without_errors() {
        for (code, text) in LANGUAGES {
            if let Err((_, errors)) = FluentResource::try_new(text.to_owned()) {
                let lines: Vec<String> = errors
                    .iter()
                    .map(|e| {
                        let at = e.pos.start;
                        let line = text[..at].lines().count();
                        format!("line {line}: {:?}", e.kind)
                    })
                    .collect();
                panic!("{code}.ftl: {}", lines.join("; "));
            }
        }
    }

    /// Each message's text in a file: its first line and the lines that continue it.
    fn messages(text: &str) -> HashMap<String, String> {
        let mut out = HashMap::new();
        let mut current: Option<String> = None;
        for line in text.lines() {
            if let Some((id, rest)) = line.split_once(" =").filter(|(id, _)| {
                !id.is_empty()
                    && id
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
            }) {
                out.insert(id.to_owned(), rest.to_owned());
                current = Some(id.to_owned());
            } else if line.starts_with(' ') || line.starts_with('}') {
                if let Some(id) = &current {
                    if let Some(t) = out.get_mut(id) {
                        t.push_str(line)
                    }
                }
            } else {
                current = None;
            }
        }
        out
    }

    fn variables(text: &str) -> Vec<String> {
        let mut found: Vec<String> = text
            .split("$")
            .skip(1)
            .map(|rest| {
                rest.chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                    .collect()
            })
            .collect();
        found.sort();
        found.dedup();
        found
    }

    #[test]
    fn every_language_puts_in_the_same_things() {
        let original = messages(LANGUAGES[0].1);
        for (code, text) in &LANGUAGES[1..] {
            for (id, said) in messages(text) {
                let Some(source) = original.get(&id) else {
                    panic!("{code} has {id}, which the original doesn't");
                };
                assert_eq!(variables(source), variables(&said), "{code} {id}");
            }
        }
    }

    #[test]
    fn every_language_has_every_word_and_plurals_follow_the_language() {
        for (code, _) in LANGUAGES {
            for id in ids() {
                let said = tr_in(code, &id, &[("count", 2.into()), ("name", "x".into())]);
                assert!(said != id, "{code} has no {id}");
                if code != "zh-CN" {
                    assert!(
                        !said.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)),
                        "{code} {id}: {said}"
                    );
                }
            }
        }
        assert_eq!(
            tr_in("en", "changes-files", &[("count", 1.into())]),
            "1 file changed"
        );
        assert_eq!(
            tr_in("en", "changes-files", &[("count", 3.into())]),
            "3 files changed"
        );
        assert_eq!(
            tr_in("zh-CN", "changes-files", &[("count", 3.into())]),
            "3 个文件有改动"
        );
        assert_eq!(
            tr_in("xx", "nav-graph", &[]),
            tr_in("en", "nav-graph", &[]),
            "an unknown language says English"
        );
        // Russian and Arabic pick the form by the number (CLDR): Russian has one, few and many; Arabic has six.
        let ru = |n: i64| tr_in("ru", "changes-files", &[("count", n.into())]);
        assert_eq!(ru(1), "1 файл изменён");
        assert_eq!(ru(3), "3 файла изменено");
        assert_eq!(ru(5), "5 файлов изменено");
        assert_eq!(ru(21), "21 файл изменён");
        let passed = |n: i64| tr_in("ru", "redlines-all-passed", &[("total", n.into())]);
        assert_eq!(passed(1), "Пройдена");
        assert_eq!(passed(21), "Все 21 пройдены");
        let ar: Vec<String> = [0, 1, 2, 3, 11, 100]
            .iter()
            .map(|n| tr_in("ar", "changes-files", &[("count", (*n as i64).into())]))
            .collect();
        let mut forms = ar.clone();
        forms.sort();
        forms.dedup();
        assert_eq!(forms.len(), 6, "{ar:?}");
        assert_eq!(tr_in("en", "no-such-word", &[]), "no-such-word");
        assert!(super::original_in("en", "Passed").contains("通过"));
        assert_eq!(super::original_in("en", "not a message"), "not a message");
        let mut role = serde_json::json!({"id": "backend", "label": "后端", "duty": "自己写的"});
        let base = role.clone();
        role_shown(&mut role);
        assert_eq!(role, base, "Chinese keeps the original");
        assert!(super::plain_number("3"));
        assert!(!super::plain_number("0042"));
        assert!(!super::plain_number("1e5"));
        assert!(!set("xx"));
    }
}
