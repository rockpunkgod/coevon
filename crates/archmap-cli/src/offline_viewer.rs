//! Serialize user-supplied text and JSON into distinct slots of the standalone viewer, in the page's language.
use archmap_infra::i18n;
use serde_json::Value;

/// JSON that can sit inside a `<script>` element: nothing in it can close the element or start markup.
fn script_json(value: &Value) -> Result<String, String> {
    let json = serde_json::to_string(value).map_err(|e| e.to_string())?;
    Ok(json
        .replace('&', r"\u0026")
        .replace('<', r"\u003c")
        .replace('>', r"\u003e"))
}

/// Whether a page written before goes down to functions: its data, in its own element, has them. A page that can't be
/// read this way (another program's, or damaged) has none.
pub fn carries_functions(html: &str) -> bool {
    const OPEN: &str = r#"<script type="application/json" id="arch-data">"#;
    // The data can't hold `</script>`: `<` is written escaped (see `script_json`).
    html.split_once(OPEN)
        .and_then(|(_, rest)| rest.split_once("</script>"))
        .and_then(|(data, _)| serde_json::from_str::<Value>(data).ok())
        .is_some_and(|page| page["drill"].is_object())
}

/// The page for a map. `lang` is one of the interface languages (an unknown one reads as English): it picks the page's
/// words, its title and its direction; the map's own text stays as written.
pub fn render(project: &str, page: &Value, lang: &str) -> Result<String, String> {
    const TEMPLATE: &str = include_str!("../../../assets/viewer-v31.html");
    let lang = i18n::LANGUAGES
        .iter()
        .map(|(code, _)| *code)
        .find(|code| *code == lang)
        .unwrap_or("en");
    let slot = |text: &'static str, name: &str| {
        text.split_once(name)
            .ok_or_else(|| format!("离线模板缺少 {name} 槽位"))
    };
    let (head, rest) = slot(TEMPLATE, "__ARCH_LANG__")?;
    let (between, rest) = slot(rest, "__ARCH_DIR__")?;
    let (prefix, body) = slot(rest, "__ARCH_TITLE__")?;
    let (middle, rest) = slot(body, "/*__ARCH_DATA__*/")?;
    let (gap, suffix) = slot(rest, "/*__ARCH_WORDS__*/")?;
    let title = i18n::tr_in(lang, "viewer-title", &[("project", project.into())])
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let payload = script_json(page)?;
    let mut words = i18n::page_words(lang);
    // Orders copied from the page keep the agents' own (Chinese) words; in another language they also ask the agent to
    // reply in it, as the window's do.
    words.insert("@reply".into(), i18n::reply_line_in(lang).into());
    let words = script_json(&Value::Object(words))?;
    let pieces: [&str; 11] = [
        head,
        lang,
        between,
        i18n::direction(lang),
        prefix,
        &title,
        middle,
        &payload,
        gap,
        &words,
        suffix,
    ];
    let mut html = String::with_capacity(pieces.iter().map(|p| p.len()).sum());
    for piece in pieces {
        html.push_str(piece);
    }
    Ok(html)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_page_is_in_its_language_and_keeps_markup_out_of_its_data() {
        let page = json!({"project": "</script><b>", "stages": []});
        let zh = render("A&B <x>", &page, "zh-CN").unwrap();
        assert!(zh.starts_with("<html lang=\"zh-CN\" dir=\"ltr\">"));
        assert!(zh.contains("<title>A&amp;B &lt;x&gt; 架构地图</title>"));
        assert!(!zh.contains("</script><b>") && zh.contains(r"\u003c/script\u003e"));
        assert!(zh.contains(r#""@reply":"""#));
        let ar = render("Demo", &page, "ar").unwrap();
        assert!(ar.starts_with("<html lang=\"ar\" dir=\"rtl\">"));
        assert!(ar.contains("【回复语言】"));
        let unknown = render("Demo", &page, "xx").unwrap();
        assert!(unknown.starts_with("<html lang=\"en\" dir=\"ltr\">"));
        assert!(unknown.contains("<title>Demo architecture map</title>"));
        assert!(!carries_functions(&zh));
        let drill = json!({"project": "</script>", "drill": {"v": 1, "n": ["run"]}});
        assert!(carries_functions(&render("Demo", &drill, "en").unwrap()));
        assert!(!carries_functions("<html>not a map page</html>"));
        for html in [&zh, &ar, &unknown] {
            for slot in [
                "__ARCH_LANG__",
                "__ARCH_DIR__",
                "__ARCH_TITLE__",
                "/*__ARCH_DATA__*/",
                "/*__ARCH_WORDS__*/",
            ] {
                assert!(!html.contains(slot), "{slot}");
            }
        }
    }
}
