//! The options of a conversation that has no tools and no project.
use std::path::Path;

pub(in crate::agents) fn material_arguments(
    model: &str,
    effort: Option<&str>,
    schema: Option<&str>,
    settings: &Path,
    mcp: &Path,
) -> Result<Vec<String>, String> {
    let mut args: Vec<String> = [
        "--print",
        "--input-format",
        "stream-json",
        "--output-format",
        "stream-json",
        "--verbose",
        "--no-session-persistence",
        "--max-turns",
        // Claude Code requests another turn to call StructuredOutput if the first
        // turn returns plain text. A one-turn limit can cut off that handoff.
        if schema.is_some() { "2" } else { "1" },
        "--restricted",
        "--safe-mode",
        "--no-chrome",
        "--setting-sources=",
        "--strict-mcp-config",
        "--disable-slash-commands",
        "--permission-mode",
        "dontAsk",
        "--permission-prompts",
        "none",
        "--tools=",
        "--include-partial-messages",
        "--system-prompt",
        "Review only the supplied plain text.",
        "--model",
        model,
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    if let Some(schema) = schema {
        args.retain(|arg| arg != "--no-session-persistence");
        args.extend([
            "--json-schema".into(),
            crate::agents::team::client_schema(schema)?,
        ]);
    }
    args.push("--mcp-config".into());
    args.push(mcp.to_str().ok_or("无效 MCP 配置路径")?.into());
    args.push("--settings".into());
    args.push(settings.to_str().ok_or("无效设置路径")?.into());
    if let Some(e) = effort {
        args.extend(["--effort".into(), e.into()]);
    }
    Ok(args)
}
