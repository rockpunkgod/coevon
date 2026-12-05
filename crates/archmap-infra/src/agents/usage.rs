use super::AgentEvent;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::HashMap, time::Duration};

/// Cumulative provider counters for this invocation. A missing counter has no known value.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsageCounts {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calls: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_tokens: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_tokens: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cached_tokens: Option<u64>,
}

impl UsageCounts {
    /// Replace the contribution of a message when the client repeats its ID with updated usage.
    fn replace(&mut self, old: Self, new: Self) {
        for (total, old, new) in [
            (&mut self.calls, old.calls, new.calls),
            (&mut self.input_tokens, old.input_tokens, new.input_tokens),
            (
                &mut self.output_tokens,
                old.output_tokens,
                new.output_tokens,
            ),
            (
                &mut self.cached_tokens,
                old.cached_tokens,
                new.cached_tokens,
            ),
        ] {
            if let Some(n) = new {
                *total = Some(
                    total
                        .unwrap_or(0)
                        .saturating_sub(old.unwrap_or(0))
                        .saturating_add(n),
                );
            }
        }
    }

    fn update(&mut self, newer: Self) {
        self.calls = newer.calls.or(self.calls);
        self.input_tokens = newer.input_tokens.or(self.input_tokens);
        self.output_tokens = newer.output_tokens.or(self.output_tokens);
        self.cached_tokens = newer.cached_tokens.or(self.cached_tokens);
    }

    fn tokens(usage: &Value, cached: &str) -> Self {
        Self {
            input_tokens: usage["input_tokens"].as_u64(),
            output_tokens: usage["output_tokens"].as_u64(),
            cached_tokens: usage[cached].as_u64(),
            calls: None,
        }
    }

    /// Claude reports its input in three parts: new input, input written to the prompt cache and input read from it. The input
    /// shown is their sum, which is what Codex reports as its input; the part read from the cache is shown as cached, as Codex's is.
    fn claude(usage: &Value) -> Self {
        let written = usage["cache_creation_input_tokens"].as_u64().unwrap_or(0);
        let read = usage["cache_read_input_tokens"].as_u64();
        Self {
            input_tokens: usage["input_tokens"]
                .as_u64()
                .map(|n| n.saturating_add(written).saturating_add(read.unwrap_or(0))),
            output_tokens: usage["output_tokens"].as_u64(),
            cached_tokens: read,
            calls: None,
        }
    }

    fn emit(self, duration_ms: Option<u64>, sink: &mut impl FnMut(AgentEvent)) {
        if self != Self::default() || duration_ms.is_some() {
            sink(AgentEvent::Usage {
                counts: self,
                duration_ms,
            });
        }
    }
}

#[derive(Default)]
pub(super) struct ClaudeUsage {
    messages: HashMap<String, UsageCounts>,
    totals: UsageCounts,
}

impl ClaudeUsage {
    pub fn assistant(&mut self, event: &Value, sink: &mut impl FnMut(AgentEvent)) {
        let message = &event["message"];
        if !message.is_object() || message["model"] == "<synthetic>" {
            return;
        }
        let mut counts = UsageCounts::claude(&message["usage"]);
        counts.calls = Some(1);
        let mut previous = UsageCounts::default();
        if let Some(id) = message["id"]
            .as_str()
            .filter(|id| !id.is_empty())
            .or_else(|| event["uuid"].as_str().filter(|id| !id.is_empty()))
        {
            let stored = self.messages.entry(id.to_owned()).or_default();
            previous = *stored;
            stored.update(counts);
            if previous == *stored {
                return;
            }
        }
        self.totals.replace(previous, counts);
        self.totals.emit(None, sink);
    }

    pub fn result(&self, result: &Value, sink: &mut impl FnMut(AgentEvent)) {
        let mut receipt = UsageCounts::claude(&result["usage"]);
        receipt.calls = result["num_turns"].as_u64();
        let mut counts = self.totals;
        counts.update(receipt);
        counts.emit(result["duration_ms"].as_u64(), sink);
    }
}

pub(super) fn codex(result: &Value, sink: &mut impl FnMut(AgentEvent)) {
    UsageCounts::tokens(&result["usage"], "cached_input_tokens").emit(None, sink);
}

pub(super) fn gemini(result: &Value, sink: &mut impl FnMut(AgentEvent)) {
    let usage = result.get("usage").unwrap_or(&result["stats"]);
    let mut counts = UsageCounts::tokens(usage, "cache_read_tokens");
    counts.cached_tokens = counts
        .cached_tokens
        .or_else(|| usage["cached_tokens"].as_u64())
        .or_else(|| usage["cached"].as_u64());
    counts.calls = result["num_turns"]
        .as_u64()
        .or_else(|| usage["num_turns"].as_u64())
        .or_else(|| usage["calls"].as_u64());
    counts.emit(None, sink);
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunUsage {
    pub actions: u64,
    pub seconds: u64,
    #[serde(flatten)]
    pub counts: UsageCounts,
}

impl RunUsage {
    /// A total is known only when every included run reported that counter.
    pub fn add(&mut self, other: Self) {
        let sum = |a: Option<u64>, b: Option<u64>| Some(a?.saturating_add(b?));
        self.actions = self.actions.saturating_add(other.actions);
        self.seconds = self.seconds.saturating_add(other.seconds);
        self.counts.calls = sum(self.counts.calls, other.counts.calls);
        self.counts.input_tokens = sum(self.counts.input_tokens, other.counts.input_tokens);
        self.counts.output_tokens = sum(self.counts.output_tokens, other.counts.output_tokens);
        self.counts.cached_tokens = sum(self.counts.cached_tokens, other.counts.cached_tokens);
    }
}

#[derive(Default)]
pub struct RunMeter {
    pub actions: u64,
    pub elapsed: Duration,
    counts: UsageCounts,
    duration_ms: Option<u64>,
}

impl RunMeter {
    pub fn observe(&mut self, event: &AgentEvent) {
        match event {
            AgentEvent::Activity(_) => self.actions = self.actions.saturating_add(1),
            AgentEvent::Elapsed(elapsed) => self.elapsed = *elapsed,
            AgentEvent::Usage {
                counts,
                duration_ms,
            } => {
                self.counts.update(*counts);
                self.duration_ms = duration_ms.or(self.duration_ms);
            }
            _ => {}
        }
    }

    pub fn finish(&self) -> RunUsage {
        RunUsage {
            actions: self.actions,
            seconds: self
                .duration_ms
                .map(Duration::from_millis)
                .unwrap_or(self.elapsed)
                .as_secs(),
            counts: self.counts,
        }
    }
}
