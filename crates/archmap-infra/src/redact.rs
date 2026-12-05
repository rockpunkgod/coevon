//! Credential filter shared by stored executor actions and every user-visible projection.
use crate::i18n::say;
use regex::Regex;
use std::{borrow::Cow, sync::LazyLock};

static SECRET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?ix)
    (?:authorization|proxy[-_]authorization|set-cookie|cookie|(?:[\w.-]+[-_])?(?:api[-_]?key|access[-_]?token|refresh[-_]?token|auth[-_]?token|password|passwd|secret|client[-_]?secret)|token)
    (?:[\s"'\\]*[:=]|\s+(?:bearer|basic)\s+) |
    (?:^|[\s"'])--?(?:[\w.-]+[-_])?(?:api[-_]?key|access[-_]?token|refresh[-_]?token|token|password|passwd|secret)\b |
    \b(?:bearer|basic)\s+[a-z0-9+/=_-]{12,} |
    \b(?:sk-(?:ant-)?|gh[pousr]_|github_pat_|xox[baprs]-)[a-z0-9_-]{15,} |
    \beyJ[a-z0-9_-]{8,}\.[a-z0-9_-]+\.[a-z0-9_-]+ |
    ://[^/\s]+:[^/@\s]+@
"#).expect("valid credential markers")
});
pub fn contains_secret(text: &str) -> bool {
    SECRET.is_match(text) || text.contains("PRIVATE KEY-----")
}
pub fn display(text: &str) -> Cow<'_, str> {
    if !contains_secret(text) {
        return Cow::Borrowed(text);
    }
    let mut hidden = false;
    let mut pending_value = false;
    let mut output = String::new();
    for line in text.split_inclusive('\n') {
        if line.contains("-----BEGIN ") && line.contains("PRIVATE KEY-----") {
            hidden = true;
        }
        let end = line.contains("-----END ") && line.contains("PRIVATE KEY-----");
        let matched = SECRET.is_match(line);
        let trimmed = line.trim_end().trim_end_matches(',').trim_end();
        let awaits_value = matched
            && (trimmed.ends_with(':')
                || trimmed.trim_start().starts_with(['\'', '"'])
                    && trimmed
                        .trim_start()
                        .get(1..)
                        .is_some_and(|s| s.starts_with('-') && !s.contains([' ', ':', '='])));
        if hidden || end || matched || pending_value {
            output.push_str(&say("redact-credentials-hidden", &[]));
            if line.ends_with('\n') {
                output.push('\n');
            }
        } else {
            output.push_str(line);
        }
        pending_value = awaits_value;
        if end {
            hidden = false;
        }
    }
    Cow::Owned(output)
}
