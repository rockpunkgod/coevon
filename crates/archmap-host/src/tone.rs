//! The few visual meanings the host assigns. The window chooses how each one looks.
use serde::Serialize;
use std::{borrow::Cow, path::Path};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tone {
    Accent,
    Success,
    Warn,
    Danger,
    Neutral,
}

/// Task phases come from `task_view::Detail`. Attention beats progress.
pub fn phase_tone(phase: &str) -> Tone {
    // Phases are sorted by their original words, whatever language they were said in.
    let original = archmap_infra::i18n::original(phase);
    let has = |words: &[&str]| words.iter().any(|word| original.contains(word));
    if has(&["复核异常"]) {
        Tone::Warn
    } else if has(&["失败", "退回", "拒绝", "越界", "受阻"]) {
        Tone::Danger
    } else if has(&["待", "停止", "部分", "回执", "过期"]) {
        Tone::Warn
    } else if has(&["执行中", "操作中", "实施中", "验收中"]) {
        Tone::Accent
    } else if has(&["已合入", "已应用", "通过"]) {
        Tone::Success
    } else {
        Tone::Neutral
    }
}

/// Strips Windows extended-length prefixes for display. File access keeps the real path.
pub fn display_path_str(raw: &str) -> Cow<'_, str> {
    if let Some(unc) = raw.strip_prefix(r"\\?\UNC\") {
        Cow::Owned(format!(r"\\{unc}"))
    } else {
        Cow::Borrowed(raw.strip_prefix(r"\\?\").unwrap_or(raw))
    }
}
pub fn display_path(path: &Path) -> String {
    display_path_str(&path.display().to_string()).into_owned()
}

/// Shortens absolute paths inside `root`. Anything outside keeps its full path.
pub fn relative(path: &str, root: &Path) -> String {
    let normal = |text: &str| display_path_str(text).replace('\\', "/");
    let (full, root) = (normal(path), normal(&root.display().to_string()));
    match full.get(..root.len()) {
        Some(start) if start.eq_ignore_ascii_case(&root) => full[root.len()..]
            .strip_prefix('/')
            .map_or_else(|| full.clone(), str::to_owned),
        _ => full,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unfinished_phases_never_look_finished() {
        for phase in [
            "验收已确认，待合入",
            "待确认验收",
            "已提交，待合入",
            "执行未结束，待核对",
            "部分阶段已交付",
            "已停止",
        ] {
            assert_eq!(phase_tone(phase), Tone::Warn, "{phase}");
        }
        assert_eq!(phase_tone("已合入"), Tone::Success);
        assert_eq!(phase_tone("已合入，复核异常"), Tone::Warn);
        assert_eq!(phase_tone("合入已拒绝"), Tone::Danger);
    }

    #[test]
    fn display_paths_hide_windows_prefixes() {
        for (raw, shown) in [
            (r"\\?\G:\docs\arch-map.json", r"G:\docs\arch-map.json"),
            (r"\\?\UNC\server\share\map.json", r"\\server\share\map.json"),
            ("docs/arch-map.json", "docs/arch-map.json"),
        ] {
            assert_eq!(display_path_str(raw), shown);
        }
    }

    #[test]
    fn only_paths_inside_the_worktree_are_shortened() {
        let repo = Path::new(r"\\?\D:\tasks\run-1\work");
        for (path, shown) in [
            (r"D:\tasks\run-1\work\src\a.rs", "src/a.rs"),
            (r"d:/tasks/run-1/work/src/a.rs", "src/a.rs"),
            (
                r"D:\tasks\run-1\workshop\a.rs",
                "D:/tasks/run-1/workshop/a.rs",
            ),
            (r"C:\outside\a.rs", "C:/outside/a.rs"),
            ("src/中文.rs", "src/中文.rs"),
        ] {
            assert_eq!(relative(path, repo), shown);
        }
    }
}
