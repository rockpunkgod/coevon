//! Inventory queries use the provider control channel and never submit a user prompt.
use super::{guarded_command, process, Provider};
use crate::i18n::say;
use serde::Serialize;
use serde_json::Value;
use std::{sync::atomic::AtomicBool, time::Duration};

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct ModelInfo {
    pub id: String,
    pub label: String,
    pub efforts: Vec<String>,
}

pub fn models(provider: Provider, cancel: &AtomicBool) -> Result<Vec<ModelInfo>, String> {
    let mut cmd = guarded_command(provider, cancel)?;
    let scratch = tempfile::tempdir().map_err(|e| e.to_string())?;
    cmd.current_dir(scratch.path());
    let mut input = Vec::new();
    match provider {
        Provider::Codex => {
            cmd.args(["debug", "models"]);
        }
        Provider::Gemini => {
            cmd.arg("models");
        }
        Provider::Claude => {
            cmd.args([
                "--print",
                "--input-format",
                "stream-json",
                "--output-format",
                "stream-json",
                "--verbose",
                "--no-session-persistence",
                "--restricted",
                // The conversation ignores the user's own settings too, so the list describes the same Claude.
                "--setting-sources=",
                "--strict-mcp-config",
                "--settings",
                r#"{"disableAllHooks":true}"#,
                "--disable-slash-commands",
                "--permission-mode",
                "dontAsk",
                "--permission-prompts",
                "none",
                "--tools",
                "",
            ]);
            input.extend_from_slice(b"{\"type\":\"control_request\",\"request_id\":\"models\",\"request\":{\"subtype\":\"initialize\"}}\n");
        }
    }
    let mut out = String::new();
    let status = process::query(cmd, input, cancel, Duration::from_secs(40), |line| {
        if out.len() + line.len() > 4 * 1024 * 1024 {
            return Err(say("agents-catalog-model-list-too-large", &[]));
        }
        out.push_str(line);
        out.push('\n');
        Ok(())
    })?;
    if !status.success() {
        return Err(say(
            "agents-catalog-looking-up-model-list",
            &[("status", &status)],
        ));
    }
    parse(provider, &out)
}

fn parse(provider: Provider, text: &str) -> Result<Vec<ModelInfo>, String> {
    let mut models = Vec::new();
    if provider == Provider::Gemini {
        for line in text.lines() {
            if let Some((id, label)) = line.trim().split_once(char::is_whitespace) {
                if id
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.'))
                    && !label.trim().is_empty()
                    && id.contains('-')
                {
                    let efforts = id
                        .rsplit_once('-')
                        .filter(|(_, e)| {
                            matches!(*e, "low" | "medium" | "high" | "xhigh" | "max" | "ultra")
                        })
                        .map(|(_, e)| vec![e.into()])
                        .unwrap_or_default();
                    models.push(ModelInfo {
                        id: id.into(),
                        label: label.trim().into(),
                        efforts,
                    });
                }
            }
        }
    } else {
        let json = if provider == Provider::Codex {
            serde_json::from_str::<Value>(text).map_err(|e| e.to_string())?["models"].take()
        } else {
            text.lines()
                .filter_map(|l| serde_json::from_str::<Value>(l).ok())
                .find_map(|mut p| {
                    (p["type"] == "control_response" && p["response"]["request_id"] == "models")
                        .then(|| p["response"]["response"]["models"].take())
                })
                .ok_or(say("agents-catalog-claude-didn-t-answer", &[]))?
        };
        let codex = provider == Provider::Codex;
        let mut entries: Vec<_> = json
            .as_array()
            .ok_or(say("agents-catalog-model-list-isn-t", &[]))?
            .iter()
            .collect();
        if !codex {
            // `default` repeats a model that another entry also names. That entry has the model's own label.
            entries.sort_by_key(|m| m["value"] == "default");
        }
        for m in entries {
            if codex && m["visibility"] != "list" {
                continue;
            }
            let name = |key: &str| m[key].as_str().filter(|s| !s.is_empty());
            // Claude lists most models by an alias, and `resolvedModel` is the model the alias stands for now. That is
            // the one to ask for and compare with, even when it turns out not to be a Claude model.
            let id = if codex {
                name("slug")
            } else {
                name("resolvedModel").or_else(|| name("value"))
            };
            let Some(id) = id else {
                continue;
            };
            if !codex && models.iter().any(|known: &ModelInfo| known.id == id) {
                continue;
            }
            let label = m[if codex { "display_name" } else { "displayName" }]
                .as_str()
                .unwrap_or(id);
            let efforts = m[if codex {
                "supported_reasoning_levels"
            } else {
                "supportedEffortLevels"
            }]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|e| {
                if codex {
                    e["effort"].as_str()
                } else {
                    e.as_str()
                }
            })
            .map(str::to_owned)
            .collect();
            models.push(ModelInfo {
                id: id.into(),
                label: label.into(),
                efforts,
            });
        }
    }
    if models.is_empty() {
        Err(say("agents-catalog-client-returned-no-models", &[]))
    } else {
        Ok(models)
    }
}

#[cfg(test)]
mod tests {
    use super::{super::claude_model_is_exact, *};
    use serde_json::json;

    fn claude(models: Value) -> Vec<ModelInfo> {
        let reply = json!({"type":"control_response","response":{"request_id":"models","response":{"models":models}}});
        parse(Provider::Claude, &format!("not json\n{reply}\n")).unwrap()
    }
    fn usable(models: &[ModelInfo]) -> Vec<&str> {
        models
            .iter()
            .map(|m| m.id.as_str())
            .filter(|id| claude_model_is_exact(id))
            .collect()
    }

    #[test]
    fn claude_aliases_become_the_exact_models_they_stand_for() {
        let models = claude(json!([
            {"value":"default","resolvedModel":"claude-opus-5-5","displayName":"Default (recommended)","supportedEffortLevels":["low"]},
            {"value":"opus","resolvedModel":"claude-opus-5-5","displayName":"Opus","supportedEffortLevels":["low","max"]},
            {"value":"claude-fable-5-2[1m]","resolvedModel":"claude-fable-5-2[1m]","displayName":"Fable"},
            {"value":"sonnet","resolvedModel":"claude-sonnet-5-5","displayName":"Sonnet"},
            {"value":"haiku","resolvedModel":"claude-haiku-5-5","displayName":"Haiku"}
        ]));
        assert_eq!(
            usable(&models),
            ["claude-opus-5-5", "claude-sonnet-5-5", "claude-haiku-5-5"]
        );
        let opus: Vec<_> = models
            .iter()
            .filter(|m| m.id == "claude-opus-5-5")
            .collect();
        assert_eq!(opus.len(), 1);
        assert_eq!(opus[0].label, "Opus");
        assert_eq!(opus[0].efforts, ["low", "max"]);
    }

    #[test]
    fn a_claude_name_that_stands_for_another_model_is_not_usable() {
        let models = claude(json!([
            {"value":"default","resolvedModel":"other-model[1m]","displayName":"Default (recommended)"},
            {"value":"opus","resolvedModel":"other-model[1m]","displayName":"Opus"},
            {"value":"claude-sonnet-5","resolvedModel":"other-model","displayName":"Sonnet 5"},
            {"value":"claude-sonnet-5-5","resolvedModel":"claude-sonnet-5-5","displayName":"Sonnet"}
        ]));
        assert_eq!(usable(&models), ["claude-sonnet-5-5"]);
        assert!(models.iter().any(|m| m.id == "other-model"));
    }

    #[test]
    fn a_client_that_does_not_resolve_aliases_still_lists_its_exact_models() {
        let models = claude(json!([{"value":"opus"},{"value":"claude-sonnet-5-5"}]));
        assert_eq!(usable(&models), ["claude-sonnet-5-5"]);
    }
}
