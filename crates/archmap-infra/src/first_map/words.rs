//! Words Coevon contributes to a draft. The language belongs to the drafting job.
use crate::i18n::{tr_in, LANGUAGES};
use fluent_bundle::FluentValue;
use serde_json::{Map, Value};
use std::{borrow::Borrow, collections::BTreeSet};

pub(crate) struct Words {
    lang: &'static str,
}

impl Words {
    pub(super) fn new(lang: &str) -> Self {
        Self {
            lang: LANGUAGES
                .iter()
                .find(|(code, _)| *code == lang)
                .map_or(super::DEFAULT_LANGUAGE, |(code, _)| *code),
        }
    }

    pub(super) fn say(&self, id: &str, args: &[(&str, FluentValue)]) -> String {
        tr_in(self.lang, id, args)
    }

    fn counted_summary(&self, id: &str, stages: usize, steps: usize) -> String {
        self.say(
            id,
            &[
                ("stages", (stages as i64).into()),
                ("steps", (steps as i64).into()),
            ],
        )
    }

    pub(super) fn summary(&self, stages: usize, steps: usize) -> String {
        self.counted_summary("first-map-summary", stages, steps)
    }

    pub(super) fn list<T: Borrow<str>>(&self, items: &[T]) -> String {
        items.join(&self.say("first-map-list-sep", &[]))
    }

    pub(super) fn lane(&self, id: &str) -> String {
        self.say(&format!("first-map-lane-{id}"), &[])
    }

    pub(super) fn context(&self, kind: &str) -> String {
        let key = match kind {
            "入口" => "entry",
            "启动" => "startup",
            "中断" => "isr",
            "中断回调" => "callback",
            "任务/线程" => "task",
            "定时" => "timer",
            "帧循环" => "frame",
            "宿主扩展点" => "host",
            _ => return kind.to_owned(),
        };
        self.say(&format!("first-map-context-{key}"), &[])
    }
}

pub fn nothing_to_draw(lang: &str) -> String {
    Words::new(lang).say("first-map-nothing-to-draw", &[])
}

pub fn is_nothing_to_draw(reason: &str) -> bool {
    LANGUAGES
        .iter()
        .any(|(lang, _)| reason == nothing_to_draw(lang))
}

/// A draft can finish after the window has switched languages.
pub fn is_own_reason(reason: &str) -> bool {
    LANGUAGES.iter().any(|(lang, _)| {
        let words = Words::new(lang);
        [
            "first-map-nothing-to-draw",
            "first-map-none-passed",
            "first-map-still-problems",
        ]
        .iter()
        .any(|id| reason == words.say(id, &[]))
            || [
                ("first-map-malformed", "problem"),
                ("first-map-unchecked", "problems"),
            ]
            .iter()
            .any(|(id, arg)| {
                let prefix = words.say(id, &[(arg, "".into())]);
                !prefix.is_empty() && reason.starts_with(&prefix)
            })
    })
}

/// Mark the original generated words as reviewed, in the language saved in the map.
pub fn reviewed(map: &mut Map<String, Value>) {
    if let Some(Value::String(version)) = map.get_mut("version") {
        if LANGUAGES
            .iter()
            .any(|(lang, _)| *version == tr_in(lang, "first-map-version", &[]))
        {
            *version = "1".into();
        }
    }
    let stages = map.get("stages").and_then(Value::as_array);
    let steps = stages
        .into_iter()
        .flatten()
        .map(|s| s["nodes"].as_array().map_or(0, Vec::len))
        .sum();
    let stage_count = stages.map_or(0, Vec::len);
    let Some(Value::String(summary)) = map.get_mut("summary") else {
        return;
    };
    // A generated summary has at most two numbers. Avoid quadratic work on free-form agent text.
    let mut runs = summary
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty());
    let mut counts = BTreeSet::from([0, 1, 2, stage_count, steps]);
    counts.extend(
        runs.by_ref()
            .take(2)
            .filter_map(|s| s.parse::<usize>().ok()),
    );
    if runs.next().is_none() {
        for (lang, _) in LANGUAGES {
            let words = Words::new(lang);
            for &s in &counts {
                for &n in &counts {
                    if *summary == words.summary(s, n) {
                        *summary = words.counted_summary("first-map-summary-reviewed", s, n);
                        return;
                    }
                }
            }
        }
    }
    // Preserve the historical review behaviour of edited Chinese drafts.
    if summary.starts_with("由代码推出的草图") {
        *summary = summary
            .replacen("由代码推出的草图", "由代码推出的地图", 1)
            .replace("还没有人审过。", "已经看过。");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn review_recognises_the_saved_words_even_after_the_stage_counts_change() {
        for (lang, _) in LANGUAGES {
            let w = Words::new(lang);
            let mut map = json!({"version": w.say("first-map-version", &[]), "summary": w.summary(21, 37), "stages": []});
            reviewed(map.as_object_mut().unwrap());
            assert_eq!(map["version"], "1");
            assert_eq!(
                map["summary"],
                w.counted_summary("first-map-summary-reviewed", 21, 37)
            );
        }
        let mut map = json!({"summary": "由代码推出的草图：2 段、3 步，还没有人审过。"});
        reviewed(map.as_object_mut().unwrap());
        assert_eq!(map["summary"], "由代码推出的地图：2 段、3 步，已经看过。");
        map["summary"] = "由代码推出的草图（旧版），还没有人审过。".into();
        reviewed(map.as_object_mut().unwrap());
        assert_eq!(map["summary"], "由代码推出的地图（旧版），已经看过。");
        let mut custom = json!({"summary": "My draft for 2026", "version": "2026-12-10 · main"});
        let original = custom.clone();
        reviewed(custom.as_object_mut().unwrap());
        assert_eq!(custom, original);
    }

    #[test]
    fn the_draft_reasons_are_recognised_in_each_language() {
        for (lang, _) in LANGUAGES {
            let words = Words::new(lang);
            assert!(is_nothing_to_draw(&nothing_to_draw(lang)));
            for id in [
                "first-map-nothing-to-draw",
                "first-map-none-passed",
                "first-map-still-problems",
            ] {
                assert!(is_own_reason(&words.say(id, &[])));
            }
            for (id, arg) in [
                ("first-map-malformed", "problem"),
                ("first-map-unchecked", "problems"),
            ] {
                assert!(is_own_reason(
                    &words.say(id, &[(arg, "missing file".into())])
                ));
            }
        }
        assert!(!is_nothing_to_draw("TIMEOUT"));
        assert!(!is_own_reason("ENGINE_ERROR: x"));
    }

    #[test]
    fn arabic_counts_and_numeric_folder_names() {
        assert_eq!(
            Words::new("ar").summary(1, 2),
            "مسودة مستخلصة من الكود: قسم واحد (1)، خطوتان (2). لم يراجعها أحد بعد."
        );
        assert_eq!(
            Words::new("en").say("first-map-stage-and-more", &[("name", "1.10".into())]),
            "1.10 and more"
        );
        assert_eq!(
            Words::new("unknown").summary(1, 1),
            Words::new("en").summary(1, 1)
        );
    }
}
