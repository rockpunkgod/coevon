//! Shared fact contract. A handle belongs to one checkout, source content and index instance.
use crate::Snapshot;
use serde_json::Value;
#[derive(Clone, Default, Debug)]
pub struct SymbolQuery {
    pub symbol: Option<String>,
    pub file: Option<String>,
    pub language: Option<String>,
    pub kind: Option<String>,
    pub signature_hash: Option<String>,
}
impl SymbolQuery {
    pub fn matches(&self, s: &Value) -> bool {
        let name = s["qualified_name"].as_str().unwrap_or("");
        let symbol = self.symbol.as_deref().map(|n| n.replace("::", "."));
        symbol.is_none_or(|n| {
            n == name || (!n.contains('.') && Some(n.as_str()) == name.rsplit('.').next())
        }) && [
            ("file", &self.file),
            ("language", &self.language),
            ("kind", &self.kind),
            ("signature_hash", &self.signature_hash),
        ]
        .iter()
        .all(|(k, v)| v.as_deref().is_none_or(|v| s[*k] == v))
    }
}
pub trait FactProvider {
    fn snapshot(&self) -> &Snapshot;
    fn locate(&self, at: &Snapshot, q: &SymbolQuery) -> Result<Vec<Value>, String>;
    fn impact(
        &self,
        at: &Snapshot,
        q: &SymbolQuery,
        dir: crate::Direction,
        depth: usize,
        limit: usize,
    ) -> Result<Value, String>;
}
