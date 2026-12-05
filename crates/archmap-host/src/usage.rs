use archmap_infra::agents::RunUsage;
use archmap_infra::i18n::say;
use serde_json::{Value, json};

/// How a language writes counts (CLDR): the mark between thousands, the decimal mark, whether a four-digit number is
/// grouped too, and its short words for thousands and millions. Chinese counts large numbers in 万 (ten thousands)
/// instead, so it has none.
struct Numbers {
    group: &'static str,
    decimal: char,
    group_four: bool,
    thousand: &'static str,
    million: &'static str,
}

fn numbers(code: &str) -> Numbers {
    let n = |group, decimal, group_four, thousand, million| Numbers {
        group,
        decimal,
        group_four,
        thousand,
        million,
    };
    match code {
        "fr" => n("\u{202f}", ',', true, "\u{a0}k", "\u{a0}M"),
        "es" => n(".", ',', false, "\u{a0}mil", "\u{a0}M"),
        "ru" => n("\u{a0}", ',', true, "\u{a0}тыс.", "\u{a0}млн"),
        "ar" => n(",", '.', true, "\u{a0}ألف", "\u{a0}مليون"),
        _ => n(",", '.', true, "K", "M"),
    }
}

fn token_count(n: u64) -> String {
    token_count_in(archmap_infra::i18n::current(), n)
}

fn token_count_in(code: &str, n: u64) -> String {
    if code == "zh-CN" && n >= 10_000 && n.is_multiple_of(10_000) {
        return format!("{} 万", n / 10_000);
    }
    let marks = numbers(code);
    let digits = n.to_string();
    if digits.len() == 4 && !marks.group_four {
        return digits;
    }
    let mut grouped = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            grouped.push_str(marks.group);
        }
        grouped.push(digit);
    }
    grouped
}

fn about(n: u64) -> String {
    about_in(archmap_infra::i18n::current(), n)
}

/// About how many: exact under ten thousand, then in 万 with one decimal under a hundred thousand, then whole 万. In the
/// other languages: one decimal of a thousand under a hundred thousand, whole thousands under a million, then millions,
/// each written the language's way.
fn about_in(code: &str, n: u64) -> String {
    if n < 10_000 {
        return token_count_in(code, n);
    }
    if code != "zh-CN" {
        let marks = numbers(code);
        let tenths = |x: u64, unit: u64| {
            let t = (x * 10 + unit / 2) / unit;
            if t.is_multiple_of(10) {
                format!("{}", t / 10)
            } else {
                format!("{}{}{}", t / 10, marks.decimal, t % 10)
            }
        };
        return if n < 100_000 {
            format!("{}{}", tenths(n, 1_000), marks.thousand)
        } else if n < 1_000_000 {
            format!("{}{}", (n + 500) / 1_000, marks.thousand)
        } else {
            format!("{}{}", tenths(n, 1_000_000), marks.million)
        };
    }
    if n < 100_000 {
        let tenths = (n + 500) / 1_000;
        return if tenths.is_multiple_of(10) {
            format!("{} 万", tenths / 10)
        } else {
            format!("{}.{} 万", tenths / 10, tenths % 10)
        };
    }
    format!("{} 万", (n + 5_000) / 10_000)
}

/// Every count, for a tooltip and the activity log. What came from the cache is part of the input, so it is said there.
pub fn text(usage: &RunUsage) -> String {
    let seconds = usage.seconds;
    let time = if seconds >= 60 {
        say(
            "usage-min-s",
            &[("minutes", &(seconds / 60)), ("seconds", &(seconds % 60))],
        )
    } else {
        say("usage-s", &[("seconds", &seconds)])
    };
    let mut parts = vec![
        say("usage-took", &[("time", &time)]),
        say("usage-text", &[("actions", &usage.actions)]),
    ];
    let counts = usage.counts;
    if let Some(calls) = counts.calls {
        parts.push(say("usage-text-2", &[("calls", &calls)]));
    }
    let cached = counts.cached_tokens.filter(|n| *n > 0);
    match (counts.input_tokens, cached) {
        (Some(n), Some(c)) => parts.push(say(
            "usage-tokens-in-from-cache",
            &[
                ("token_count", &token_count(n)),
                ("token_count2", &token_count(c)),
            ],
        )),
        (Some(n), None) => parts.push(say("usage-tokens-in", &[("token_count", &token_count(n))])),
        (None, Some(c)) => parts.push(say(
            "usage-tokens-from-cache",
            &[("token_count", &token_count(c))],
        )),
        (None, None) => {}
    }
    if let Some(n) = counts.output_tokens {
        parts.push(say("usage-tokens-out", &[("token_count", &token_count(n))]));
    }
    parts.join(" · ")
}

/// The one line a page shows: how long, how many actions and about how many tokens. The full counts are `text`.
pub fn short(usage: &RunUsage) -> String {
    let seconds = usage.seconds;
    let minutes = (seconds + 30) / 60;
    let time = if seconds < 60 {
        say("usage-s", &[("seconds", &seconds)])
    } else if minutes < 60 {
        say("usage-min", &[("minutes", &minutes)])
    } else if minutes.is_multiple_of(60) {
        say("usage-h", &[("hours", &(minutes / 60))])
    } else {
        say(
            "usage-h-min",
            &[("hours", &(minutes / 60)), ("minutes", &(minutes % 60))],
        )
    };
    let mut parts = vec![time];
    if usage.actions > 0 {
        parts.push(say("usage-text", &[("actions", &usage.actions)]));
    }
    let counts = usage.counts;
    let tokens = match (counts.input_tokens, counts.output_tokens) {
        (None, None) => None,
        (a, b) => Some(a.unwrap_or(0).saturating_add(b.unwrap_or(0))),
    };
    if let Some(n) = tokens.filter(|n| *n > 0) {
        parts.push(say("usage-about-tokens", &[("about", &about(n))]));
    }
    parts.join(" · ")
}

pub fn view(usage: &RunUsage) -> Value {
    let counts = usage.counts;
    let mut view = json!({"actions":usage.actions,"seconds":usage.seconds,"text":text(usage),"short":short(usage)});
    for (key, value) in [
        ("calls", counts.calls),
        ("inputTokens", counts.input_tokens),
        ("outputTokens", counts.output_tokens),
        ("cachedTokens", counts.cached_tokens),
    ] {
        if let Some(n) = value {
            view[key] = n.into();
        }
    }
    view
}

#[cfg(test)]
mod tests {
    use super::*;
    use archmap_infra::agents::UsageCounts;

    fn run(
        actions: u64,
        seconds: u64,
        input: Option<u64>,
        output: Option<u64>,
        cached: Option<u64>,
    ) -> RunUsage {
        RunUsage {
            actions,
            seconds,
            counts: UsageCounts {
                input_tokens: input,
                output_tokens: output,
                cached_tokens: cached,
                ..Default::default()
            },
        }
    }

    #[test]
    fn a_page_shows_one_short_line_and_the_tooltip_every_count() {
        let usage = run(34, 122, Some(238_685), Some(1_655), Some(220_928));
        assert_eq!(short(&usage), "2 分钟 · 34 个动作 · 约 24 万 token");
        assert_eq!(
            text(&usage),
            "用时 2 分 2 秒 · 34 个动作 · 输入 238,685 token（其中 220,928 来自缓存） · 输出 1,655 token"
        );
    }

    #[test]
    fn nothing_counted_is_left_out_of_the_short_line() {
        assert_eq!(short(&run(0, 8, None, None, None)), "8 秒");
        assert_eq!(short(&run(0, 8, Some(0), Some(0), Some(0))), "8 秒");
        assert_eq!(
            text(&run(2, 2, Some(13), None, Some(0))),
            "用时 2 秒 · 2 个动作 · 输入 13 token"
        );
    }

    #[test]
    fn each_language_writes_counts_its_own_way() {
        let both = |code: &str, n: u64| (token_count_in(code, n), about_in(code, n));
        assert_eq!(both("en", 238_685), ("238,685".into(), "239K".into()));
        assert_eq!(both("en", 23_600), ("23,600".into(), "23.6K".into()));
        assert_eq!(
            both("fr", 1_234_567),
            ("1\u{202f}234\u{202f}567".into(), "1,2\u{a0}M".into())
        );
        assert_eq!(both("es", 8_400), ("8400".into(), "8400".into()));
        assert_eq!(
            both("es", 23_600),
            ("23.600".into(), "23,6\u{a0}mil".into())
        );
        assert_eq!(
            both("ru", 238_685),
            ("238\u{a0}685".into(), "239\u{a0}тыс.".into())
        );
        assert_eq!(both("ar", 1_500_000).1, "1.5\u{a0}مليون");
        assert_eq!(both("zh-CN", 50_000), ("5 万".into(), "5 万".into()));
    }

    #[test]
    fn token_counts_are_rounded_the_way_people_say_them() {
        assert_eq!(
            short(&run(1, 30, Some(8_400), None, None)),
            "30 秒 · 1 个动作 · 约 8,400 token"
        );
        assert_eq!(
            short(&run(1, 90, Some(23_600), Some(400), None)),
            "2 分钟 · 1 个动作 · 约 2.4 万 token"
        );
        assert_eq!(
            short(&run(1, 3_600, Some(50_000), Some(0), None)),
            "1 小时 · 1 个动作 · 约 5 万 token"
        );
        assert_eq!(
            short(&run(1, 5_430, Some(1_234_567), None, None)),
            "1 小时 31 分 · 1 个动作 · 约 123 万 token"
        );
    }
}
