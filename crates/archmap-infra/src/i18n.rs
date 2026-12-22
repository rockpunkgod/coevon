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
    reply_line_in(current())
}

/// The reply line for a named language; a shared page in that language puts it under the orders it copies.
pub fn reply_line_in(code: &str) -> String {
    language_for_agents(code).map_or_else(String::new, |name| {
        format!(
            "\n\n【回复语言】用{name}写你的回复、方案、交付单和退回单；写进地图的名字和说明也用{name}。代码、文件名和命令保持原样。"
        )
    })
}

/// The interface language for a language tag or a POSIX locale: `fr`, `fr-FR`, `fr_FR.UTF-8`, `es_ES@euro`. Chinese in
/// any form is the Chinese interface (`zh_TW` included: it is the only Chinese there is). `None` for a language without
/// an interface, and for `C`, `POSIX` or nothing.
pub fn language_code(tag: &str) -> Option<&'static str> {
    let base = tag.trim().split(['.', '@']).next().unwrap_or_default();
    let primary = base
        .split(['_', '-'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    Some(match primary.as_str() {
        "zh" => "zh-CN",
        "en" => "en",
        "fr" => "fr",
        "es" => "es",
        "ru" => "ru",
        "ar" => "ar",
        _ => return None,
    })
}

/// The language a person's own system speaks, for a command meant for people: `explicit` (a `--lang`), then
/// `ARCHMAP_LANGUAGE`, then the POSIX locale (`LC_ALL`, `LC_MESSAGES`, `LANG`), then `interface` (the Windows display
/// language), then English. `env` reads a variable. A variable left out or set to `C`, `POSIX` or nothing says nothing
/// and the next one is asked; a locale naming a language there is no interface in gets English, as it would override the
/// ones after it. An unknown `explicit` or `ARCHMAP_LANGUAGE` is passed over.
pub fn resolve_language(
    explicit: Option<&str>,
    env: &dyn Fn(&str) -> Option<String>,
    interface: Option<&str>,
) -> &'static str {
    if let Some(code) = explicit.and_then(language_code) {
        return code;
    }
    if let Some(code) = env("ARCHMAP_LANGUAGE").as_deref().and_then(language_code) {
        return code;
    }
    for name in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        let Some(value) = env(name) else {
            continue;
        };
        let locale = value.trim().split(['.', '@']).next().unwrap_or_default();
        if locale.is_empty() || locale == "C" || locale == "POSIX" {
            continue;
        }
        return language_code(&value).unwrap_or("en");
    }
    interface.and_then(language_code).unwrap_or("en")
}

/// `resolve_language` for this process: its environment and, on Windows, the person's display language.
pub fn system_language(explicit: Option<&str>) -> &'static str {
    resolve_language(
        explicit,
        &|name| std::env::var(name).ok(),
        interface_language(),
    )
}

/// The Windows display language of the person signed in.
#[cfg(windows)]
fn interface_language() -> Option<&'static str> {
    // SAFETY: takes no arguments and only reads the signed-in user's setting.
    windows_language(unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() })
}

/// Other systems say their language in the locale variables.
#[cfg(not(windows))]
fn interface_language() -> Option<&'static str> {
    None
}

/// The interface language for a Windows language identifier, by its primary language (its low ten bits).
#[cfg(any(windows, test))]
fn windows_language(id: u16) -> Option<&'static str> {
    Some(match id & 0x3ff {
        0x04 => "zh-CN",
        0x09 => "en",
        0x0c => "fr",
        0x0a => "es",
        0x19 => "ru",
        0x01 => "ar",
        _ => return None,
    })
}

/// The direction a language is written in, for a page's `dir`.
pub fn direction(code: &str) -> &'static str {
    if code == "ar" {
        "rtl"
    } else {
        "ltr"
    }
}

/// The window's words a shared page shows besides its own (`viewer-*`), so both say the same things the same way.
const PAGE_SHARED: &[&str] = &[
    "nav-flow",
    "nav-graph",
    "nav-modules",
    "nav-changes",
    "action-optimize",
    "action-change",
    "action-before",
    "action-after",
    "action-config",
    "action-remove",
    "action-ask",
    "goal-accurate",
    "goal-faster",
    "goal-cheaper",
    "goal-steadier",
    "goal-lighter",
    "goal-maintainable",
    "how-receive",
    "how-read",
    "how-write",
    "how-configure",
    "how-use",
    "how-interrupt",
    "list-sep",
    "drill-brief-function",
    "drill-who-calls",
    "drill-what-calls",
    "drill-nobody-found-calling",
    "drill-calls-no-function-in",
    "drill-brief-more",
    "drill-layers-not-on-map",
    "drill-function-can-t-be",
    "drillin-line",
    "drillin-lines",
    "drillin-copied-change-order-for",
    "oneshot-problems-more",
    "signals-candidate",
    "signals-frame",
    "signals-shared",
    "signals-request",
    "signals-event",
    "signals-topic",
    "signals-env",
    "signals-message",
    "signals-emptycatch",
    "signals-resource",
    "signals-earlyexit",
    "signals-untested",
];

/// Stands for a number while a page's word is said, so the page can put its own in.
const NUMBER: &str = "\u{e000}";
/// Which plural category a number falls in, by the language's own rules (CLDR, as Fluent applies them).
const PLURAL_PROBE: &str = "coevon-plural-probe = { $n ->\n    [zero] zero\n    [one] one\n    [two] two\n    [few] few\n    [many] many\n   *[other] other\n}\n";

fn number_mark<M>(value: &FluentValue, _: &M) -> Option<String> {
    matches!(value, FluentValue::Number(_)).then(|| NUMBER.to_owned())
}

/// The words of a shared page in a language: every `viewer-*` word and the window's words it shares, by id, with each
/// argument left as `{name}` for the page to put in. A word whose form depends on a number is an object: the argument
/// that picks the form under `"#"`, the text for each plural category the language has (`one`, `few`, `other` …), and
/// under `"=0"` or `"=1"` the text for exactly that number when the language says it differently. The page picks the
/// category with `Intl.PluralRules`, which follows the same rules. A word missing in the language falls back to English,
/// then Chinese, like the window's.
pub fn page_words(code: &str) -> serde_json::Map<String, serde_json::Value> {
    let original = messages(LANGUAGES[0].1);
    let languages: Vec<PageLanguage> = [code, "en", "zh-CN"]
        .into_iter()
        .filter_map(PageLanguage::new)
        .collect();
    let mut out = serde_json::Map::new();
    let wanted = ids()
        .into_iter()
        .filter(|id| id.starts_with("viewer-"))
        .chain(PAGE_SHARED.iter().map(|id| (*id).to_owned()));
    for id in wanted {
        if out.contains_key(&id) {
            continue;
        }
        let names = original.get(&id).map(|t| variables(t)).unwrap_or_default();
        if let Some(word) = languages.iter().find_map(|l| l.word(&id, &names)) {
            out.insert(id, word);
        }
    }
    out
}

/// One language's words as a page says them: numbers marked, plural categories known.
struct PageLanguage {
    bundle: FluentBundle<FluentResource>,
    texts: HashMap<String, String>,
    /// A number for each plural category the language has, the largest of 0–200 (so no word's own text for 0 or 1
    /// stands in for a whole category), then 1.5 for a category only fractions reach.
    samples: Vec<(String, FluentValue<'static>)>,
}

impl PageLanguage {
    fn new(code: &str) -> Option<Self> {
        let (code, text) = LANGUAGES.iter().find(|(c, _)| *c == code)?;
        let id: LanguageIdentifier = code.parse().ok()?;
        let mut bundle = FluentBundle::new_concurrent(vec![id]);
        bundle.set_use_isolating(false);
        bundle.set_formatter(Some(number_mark));
        let resource = FluentResource::try_new((*text).to_owned()).unwrap_or_else(|(r, _)| r);
        bundle.add_resource(resource).ok()?;
        bundle
            .add_resource(FluentResource::try_new(PLURAL_PROBE.to_owned()).ok()?)
            .ok()?;
        let mut language = Self {
            bundle,
            texts: messages(text),
            samples: Vec::new(),
        };
        let numbers = (0..=200)
            .rev()
            .map(FluentValue::from)
            .chain([FluentValue::from(1.5)]);
        for n in numbers {
            let category = language.category(&n);
            if !language.samples.iter().any(|(c, _)| *c == category) {
                language.samples.push((category, n));
            }
        }
        Some(language)
    }

    fn say(&self, id: &str, args: &FluentArgs) -> Option<String> {
        let pattern = self.bundle.get_message(id)?.value()?;
        let mut errors = Vec::new();
        Some(
            self.bundle
                .format_pattern(pattern, Some(args), &mut errors)
                .into_owned(),
        )
    }

    fn category(&self, n: &FluentValue) -> String {
        let mut args = FluentArgs::new();
        args.set("n", n.clone());
        self.say("coevon-plural-probe", &args)
            .unwrap_or_else(|| "other".into())
    }

    /// A word with its arguments left in, or its forms when a number picks one.
    fn word(&self, id: &str, names: &[String]) -> Option<serde_json::Value> {
        let text = self.texts.get(id)?;
        let chooser = selectors(text).into_iter().next();
        let args = |n: Option<&FluentValue<'static>>| {
            let mut args: FluentArgs<'static> = FluentArgs::new();
            for name in names.iter().chain(chooser.as_ref()) {
                match n {
                    Some(n) if Some(name) == chooser.as_ref() => args.set(name.clone(), n.clone()),
                    _ => args.set(name.clone(), format!("{{{name}}}")),
                }
            }
            args
        };
        let Some(chooser) = chooser.clone() else {
            return self.say(id, &args(None)).map(Into::into);
        };
        let place = format!("{{{chooser}}}");
        let said = |n: &FluentValue<'static>| {
            self.say(id, &args(Some(n)))
                .map(|s| s.replace(NUMBER, &place))
        };
        let mut forms = serde_json::Map::new();
        forms.insert("#".into(), chooser.clone().into());
        for (category, n) in &self.samples {
            forms.insert(category.clone(), said(n)?.into());
        }
        for exact in [0, 1] {
            let n = FluentValue::from(exact);
            let text = said(&n)?;
            if forms.get(&self.category(&n)).and_then(|v| v.as_str()) != Some(text.as_str()) {
                forms.insert(format!("={exact}"), text.into());
            }
        }
        Some(forms.into())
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

/// The arguments a message's text puts in or picks a form by.
fn variables(text: &str) -> Vec<String> {
    let mut found: Vec<String> = text
        .split('$')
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

/// The arguments a message's text picks a form by (`{ $count -> … }`), in order.
fn selectors(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for rest in text.split('$').skip(1) {
        let name: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        if rest[name.len()..].trim_start().starts_with("->") && !found.contains(&name) {
            found.push(name);
        }
    }
    found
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

    #[test]
    fn a_page_says_its_words_with_the_numbers_and_names_left_for_it() {
        let en = page_words("en");
        assert_eq!(en["nav-flow"], "Flow");
        assert_eq!(en["drillin-lines"], "lines {int}–{int2}");
        assert_eq!(en["viewer-title"], "{project} architecture map");
        let steps = &en["viewer-n-steps"];
        assert_eq!(steps["#"], "count");
        assert_eq!(steps["one"], "1 step");
        assert_eq!(steps["other"], "{count} steps");
        assert!(steps.get("=0").is_none() && steps.get("=1").is_none());
        // Other arguments stay for the page around the form a number picks.
        assert_eq!(
            en["viewer-selected"]["other"],
            "Selected {label} ({count} items)"
        );
        let ru = page_words("ru");
        let forms = &ru["viewer-n-steps"];
        assert_eq!(
            [&forms["one"], &forms["few"], &forms["many"]],
            ["{count} шаг", "{count} шага", "{count} шагов"]
        );
        // The window's own words pick their form by their own argument.
        assert_eq!(ru["drill-brief-more"]["#"], "more");
        let ar = page_words("ar");
        let forms = ar["viewer-n-steps"].as_object().unwrap();
        for category in ["zero", "one", "two", "few", "many", "other"] {
            assert!(forms.contains_key(category), "{category}");
        }
        assert_eq!(page_words("zh-CN")["viewer-n-steps"], "{count} 步");
        // A language that says exactly 0 differently keeps that form for the page.
        let zh = PageLanguage::new("zh-CN").unwrap();
        let decisions = zh
            .word("title-decisions-count", &["count".to_owned()])
            .unwrap();
        assert_eq!(decisions["=0"], "待你决定，暂无");
        assert_eq!(decisions["other"], "待你决定，{count} 项");
        assert!(decisions.get("=1").is_none());
        for (code, _) in LANGUAGES {
            let words = page_words(code);
            for id in ids().into_iter().filter(|id| id.starts_with("viewer-")) {
                assert!(words.contains_key(&id), "{code} {id}");
            }
            for id in PAGE_SHARED {
                assert!(words.contains_key(*id), "{code} {id}");
            }
            let all = serde_json::Value::Object(words).to_string();
            assert!(!all.contains(NUMBER) && !all.contains("{$"), "{code}");
        }
        assert_eq!(direction("ar"), "rtl");
        assert_eq!(direction("fr"), "ltr");
        assert!(reply_line_in("zh-CN").is_empty() && reply_line_in("es").contains("西班牙语"));
    }

    #[test]
    fn a_persons_language_comes_from_the_flag_then_the_environment_then_the_system() {
        let resolve = |explicit: Option<&str>, vars: &[(&str, &str)], ui: Option<&str>| {
            let vars: HashMap<String, String> = vars
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect();
            resolve_language(explicit, &|name| vars.get(name).cloned(), ui)
        };
        let all = [
            ("ARCHMAP_LANGUAGE", "ru"),
            ("LC_ALL", "fr_FR.UTF-8"),
            ("LC_MESSAGES", "es_ES"),
            ("LANG", "ar_EG.UTF-8"),
        ];
        assert_eq!(resolve(Some("zh-CN"), &all, Some("en")), "zh-CN");
        assert_eq!(resolve(None, &all, Some("en")), "ru");
        assert_eq!(resolve(None, &all[1..], Some("en")), "fr");
        assert_eq!(resolve(None, &all[2..], Some("en")), "es");
        assert_eq!(resolve(None, &all[3..], Some("en")), "ar");
        assert_eq!(resolve(None, &[], Some("zh-CN")), "zh-CN");
        assert_eq!(resolve(None, &[], None), "en");
        // C, POSIX and empty values say nothing; an unknown flag or ARCHMAP_LANGUAGE is passed over.
        let quiet = [
            ("ARCHMAP_LANGUAGE", "xx"),
            ("LC_ALL", ""),
            ("LC_MESSAGES", "C.UTF-8"),
            ("LANG", "POSIX"),
        ];
        assert_eq!(resolve(Some("klingon"), &quiet, Some("fr")), "fr");
        // A locale in a language without an interface overrides the ones after it, in English.
        assert_eq!(
            resolve(None, &[("LC_ALL", "de_DE.UTF-8"), ("LANG", "fr_FR")], None),
            "en"
        );
        for (tag, code) in [
            ("zh_CN.UTF-8", Some("zh-CN")),
            ("zh_TW", Some("zh-CN")),
            ("zh-Hans", Some("zh-CN")),
            ("ZH", Some("zh-CN")),
            ("en_US.UTF-8", Some("en")),
            ("fr-CA", Some("fr")),
            ("es_ES@euro", Some("es")),
            ("ru_RU.KOI8-R", Some("ru")),
            ("ar", Some("ar")),
            ("ja_JP.UTF-8", None),
            ("C", None),
            ("", None),
        ] {
            assert_eq!(language_code(tag), code, "{tag}");
        }
        // Windows language identifiers: Chinese (PRC and Taiwan), English (US), French, Spanish, Russian, Arabic, German.
        for (id, code) in [
            (0x0804, Some("zh-CN")),
            (0x0404, Some("zh-CN")),
            (0x0409, Some("en")),
            (0x040c, Some("fr")),
            (0x0c0a, Some("es")),
            (0x0419, Some("ru")),
            (0x0401, Some("ar")),
            (0x0407, None),
        ] {
            assert_eq!(windows_language(id), code, "{id:#06x}");
        }
        assert!(LANGUAGES
            .iter()
            .any(|(code, _)| *code == system_language(None)));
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
