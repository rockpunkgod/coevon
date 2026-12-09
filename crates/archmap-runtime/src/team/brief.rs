use serde::{Deserialize, Serialize};
/// Only host-measured paths and bounded Git evidence enter the next prompt.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Evidence {
    pub files: Vec<String>,
    pub diff: String,
    pub rejected_preview: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Brief {
    pub original: String,
    pub task: String,
    pub upstream_summary: String,
    #[serde(
        default,
        rename = "上一轮 Coevon 记下的命令和结果",
        skip_serializing_if = "Option::is_none"
    )]
    pub recorded_commands: Option<String>,
    pub files: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diff: Option<String>,
}
impl Brief {
    pub fn new(
        original: &str,
        task: &str,
        summary: &str,
        evidence: &Evidence,
        include_diff: bool,
    ) -> Self {
        let mut diff = evidence.diff.clone();
        if !evidence.rejected_preview.is_empty() {
            diff.push_str("\nRejected changes (reference only):\n");
            diff.push_str(&evidence.rejected_preview);
        }
        Self {
            original: original.into(),
            task: task.into(),
            upstream_summary: summary.into(),
            recorded_commands: None,
            files: evidence.files.clone(),
            diff: include_diff.then_some(diff),
        }
    }
}

pub(super) fn display_command(command: &str, cwd: &str) -> String {
    let masked = if cfg!(windows) {
        // Byte offsets stay valid after ASCII case folding and separator normalization.
        let normalize = |s: &str| s.replace('\\', "/").to_ascii_lowercase();
        let path = normalize(cwd);
        let mut masked = String::new();
        let mut end = 0;
        for (offset, _) in normalize(command).match_indices(&path) {
            masked.push_str(
                command[end..offset]
                    .strip_suffix(r"\\?\")
                    .unwrap_or(&command[end..offset]),
            );
            masked.push_str("<工作目录>");
            end = offset + path.len();
        }
        masked.push_str(&command[end..]);
        masked
    } else {
        command.replace(cwd, "<工作目录>")
    };
    masked.chars().take(200).collect()
}
