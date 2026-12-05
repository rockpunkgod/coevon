use super::*;
use archmap_infra::i18n::say;
use std::io::Write;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StageDiff {
    pub before: String,
    pub after: String,
    pub truncated: bool,
    file: String,
    hash: String,
}
impl StageDiff {
    pub(super) fn save(
        work: &Worktree,
        before: &str,
        map_before: Option<&Path>,
    ) -> Result<Self, String> {
        let folder = work
            .repo
            .parent()
            .ok_or(say("integration-task-folder-missing", &[]))?;
        let after = work.tree_object()?;
        const LIMIT: usize = 48 * 1024;
        let (mut bytes, mut truncated) = work.diff_trees(before, &after, LIMIT)?;
        if let Some(map_before) = map_before {
            let (patch, cut) = work.external_patch_since(map_before, LIMIT)?;
            if !patch.is_empty() {
                bytes.extend_from_slice(
                    b"\n--- @external-map (before)\n+++ @external-map (after)\n",
                );
                bytes.extend_from_slice(patch.as_bytes());
            }
            truncated |= cut || bytes.len() > LIMIT;
            bytes.truncate(LIMIT);
        }
        let mut tmp = tempfile::Builder::new()
            .prefix("stage-")
            .suffix(".patch")
            .tempfile_in(folder)
            .map_err(|e| e.to_string())?;
        tmp.write_all(&bytes)
            .and_then(|_| tmp.as_file().sync_all())
            .map_err(|e| e.to_string())?;
        let (_, path) = tmp.keep().map_err(|e| e.to_string())?;
        let file = path
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or(say("diff-not-valid-phase-file", &[]))?
            .to_owned();
        Ok(Self {
            before: before.into(),
            after,
            truncated,
            file,
            hash: git::digest_file(&path)?,
        })
    }
    pub fn read(&self, folder: &Path) -> Result<String, String> {
        let root = dunce::canonicalize(folder).map_err(|e| e.to_string())?;
        let path = dunce::canonicalize(root.join(&self.file)).map_err(|e| e.to_string())?;
        if !self.file.starts_with("stage-")
            || !self.file.ends_with(".patch")
            || path.parent() != Some(root.as_path())
            || path.file_name().and_then(|v| v.to_str()) != Some(&self.file)
        {
            return Err(say("diff-not-valid-phase-changes", &[]));
        }
        use sha2::{Digest, Sha256};
        use std::io::Read;
        let mut bytes = Vec::new();
        fs::File::open(path)
            .and_then(|f| f.take(48 * 1024 + 1).read_to_end(&mut bytes))
            .map_err(|e| e.to_string())?;
        if bytes.len() > 48 * 1024 || format!("sha256:{:x}", Sha256::digest(&bytes)) != self.hash {
            return Err(say("diff-phase-s-changes-don", &[]));
        }
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }
}
