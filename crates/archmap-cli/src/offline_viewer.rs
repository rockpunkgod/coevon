//! Serialize user-supplied text and JSON into distinct slots of the standalone viewer.
use serde_json::Value;

pub fn render(project: &str, page: &Value) -> Result<String, String> {
    const TEMPLATE: &str = include_str!("../../../assets/viewer-v31.html");
    let (prefix, body) = TEMPLATE
        .split_once("__ARCH_TITLE__")
        .ok_or("离线模板缺少标题槽位")?;
    let (middle, suffix) = body
        .split_once("/*__ARCH_DATA__*/")
        .ok_or("离线模板缺少数据槽位")?;
    let title = project
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let json = serde_json::to_string(page).map_err(|e| e.to_string())?;
    let payload = json
        .replace('&', r"\u0026")
        .replace('<', r"\u003c")
        .replace('>', r"\u003e");
    let mut html = String::with_capacity(TEMPLATE.len() + title.len() + payload.len());
    for piece in [prefix, &title, " 架构地图", middle, &payload, suffix] {
        html.push_str(piece);
    }
    Ok(html)
}
