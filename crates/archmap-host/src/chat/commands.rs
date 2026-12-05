/// Only whitespace-delimited @paths and @"quoted paths" denote file attachments.
pub fn mentions(draft: &str) -> Vec<String> {
    let mut result = vec![];
    let mut chars = draft.chars().peekable();
    let mut boundary = true;
    while let Some(ch) = chars.next() {
        if ch == '@' && boundary {
            let quoted = chars.peek() == Some(&'"');
            if quoted {
                chars.next();
            }
            let mut name = String::new();
            while let Some(&c) = chars.peek() {
                if quoted && c == '"' {
                    chars.next();
                    break;
                }
                if !quoted && c.is_whitespace() {
                    break;
                }
                name.push(c);
                chars.next();
            }
            if !name.is_empty() && !result.contains(&name) {
                result.push(name)
            }
            boundary = false;
        } else {
            boundary = ch.is_whitespace();
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_explicit_mentions_including_quoted_paths() {
        assert_eq!(
            mentions("mail a@b.example @dir/a.rs and @\"两 个.txt\" @dir/a.rs"),
            ["dir/a.rs", "两 个.txt"]
        );
    }
}
