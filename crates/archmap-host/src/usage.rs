use archmap_infra::agents::RunUsage;
use serde_json::{Value, json};

fn token_count(n: u64) -> String {
    if n >= 10_000 && n.is_multiple_of(10_000) {
        return format!("{} 万", n / 10_000);
    }
    let digits = n.to_string();
    let mut grouped = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    grouped
}

/// About how many: exact under ten thousand, then in 万 with one decimal under a hundred thousand, then whole 万.
fn about(n: u64) -> String {
    if n < 10_000 {
        return token_count(n);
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
        format!("{} 分 {} 秒", seconds / 60, seconds % 60)
    } else {
        format!("{seconds} 秒")
    };
    let mut parts = vec![format!("用时 {time}"), format!("{} 个动作", usage.actions)];
    let counts = usage.counts;
    if let Some(calls) = counts.calls {
        parts.push(format!("{calls} 次调用"));
    }
    let cached = counts.cached_tokens.filter(|n| *n > 0);
    match (counts.input_tokens, cached) {
        (Some(n), Some(c)) => parts.push(format!(
            "输入 {} token（其中 {} 来自缓存）",
            token_count(n),
            token_count(c)
        )),
        (Some(n), None) => parts.push(format!("输入 {} token", token_count(n))),
        (None, Some(c)) => parts.push(format!("{} token 来自缓存", token_count(c))),
        (None, None) => {}
    }
    if let Some(n) = counts.output_tokens {
        parts.push(format!("输出 {} token", token_count(n)));
    }
    parts.join(" · ")
}

/// The one line a page shows: how long, how many actions and about how many tokens. The full counts are `text`.
pub fn short(usage: &RunUsage) -> String {
    let seconds = usage.seconds;
    let minutes = (seconds + 30) / 60;
    let time = if seconds < 60 {
        format!("{seconds} 秒")
    } else if minutes < 60 {
        format!("{minutes} 分钟")
    } else if minutes.is_multiple_of(60) {
        format!("{} 小时", minutes / 60)
    } else {
        format!("{} 小时 {} 分", minutes / 60, minutes % 60)
    };
    let mut parts = vec![time];
    if usage.actions > 0 {
        parts.push(format!("{} 个动作", usage.actions));
    }
    let counts = usage.counts;
    let tokens = match (counts.input_tokens, counts.output_tokens) {
        (None, None) => None,
        (a, b) => Some(a.unwrap_or(0).saturating_add(b.unwrap_or(0))),
    };
    if let Some(n) = tokens.filter(|n| *n > 0) {
        parts.push(format!("约 {} token", about(n)));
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
