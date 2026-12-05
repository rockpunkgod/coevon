/// Split an existing schema-2 code projection at its first colon. The legacy
/// reader also trims the four information separators covered by Python str.strip.
pub fn split_anchor(projection: &str) -> (&str, &str) {
    fn whitespace(ch: char) -> bool {
        ch.is_whitespace() || ('\u{001c}'..='\u{001f}').contains(&ch)
    }
    let (file, symbol) = projection.split_once(':').unwrap_or((projection, ""));
    (
        file.trim_matches(whitespace),
        symbol.trim_matches(whitespace),
    )
}
