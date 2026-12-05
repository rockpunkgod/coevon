//! The background service's words in the person's language. The same Fluent files as the window (`assets/i18n/`, one
//! per language, Chinese the original), built into the program, so both say the same things the same way. Plural forms
//! follow each language's CLDR rules (`fluent-bundle`, Mozilla's Fluent). A word missing in a language falls back to
//! Chinese, then to its id, so nothing is ever blank.
use fluent_bundle::{concurrent::FluentBundle, FluentArgs, FluentResource, FluentValue};
use std::{
    collections::HashMap,
    sync::{LazyLock, RwLock},
};
use unic_langid::LanguageIdentifier;

/// The languages there are, with their files, Chinese first (the original).
pub const LANGUAGES: [(&str, &str); 2] = [
    ("zh-CN", include_str!("../../../assets/i18n/zh-CN.ftl")),
    ("en", include_str!("../../../assets/i18n/en.ftl")),
];

static BUNDLES: LazyLock<HashMap<&'static str, FluentBundle<FluentResource>>> =
    LazyLock::new(|| {
        LANGUAGES
            .iter()
            .filter_map(|(code, text)| {
                let id: LanguageIdentifier = code.parse().ok()?;
                let mut bundle = FluentBundle::new_concurrent(vec![id]);
                // Words go into the window's own text, so no direction marks around them.
                bundle.set_use_isolating(false);
                let resource = FluentResource::try_new((*text).to_owned()).ok()?;
                bundle.add_resource(resource).ok()?;
                Some((*code, bundle))
            })
            .collect()
    });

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

/// The words for an id in a named language.
pub fn tr_in(code: &str, id: &str, args: &[(&str, FluentValue)]) -> String {
    let mut fluent = FluentArgs::new();
    for (name, value) in args {
        fluent.set(*name, value.clone());
    }
    for code in [code, "zh-CN"] {
        let Some(bundle) = BUNDLES.get(code) else {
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
            tr_in("fr", "nav-graph", &[]),
            "全图",
            "an unknown language says the original"
        );
        assert_eq!(tr_in("en", "no-such-word", &[]), "no-such-word");
        assert!(!set("xx"));
    }
}
