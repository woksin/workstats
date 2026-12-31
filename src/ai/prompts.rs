//! The `automated_prompts` config block: openings of messages that the user's own
//! automation writes into a session as if someone had typed them.
//!
//! The markers a reader knows by itself are the ones a published tool writes. A person's
//! own scripts have openings nobody else can know, so they are named in the config.

use anyhow::{Result, bail};
use serde_json::Value;
use sha2::{Digest, Sha256};

/// The longest opening that can be configured, and how much of a message a reader keeps
/// to compare against one.
pub const MAX_PROMPT_PREFIX_BYTES: usize = 64;
const MAX_PREFIXES: usize = 64;

/// Literal, case-sensitive openings. Empty when nothing is configured.
#[derive(Clone, Debug, Default)]
pub struct AutomatedPrompts {
    pi: Vec<String>,
}

impl AutomatedPrompts {
    /// Checks the block. An unknown key, a wrong type or an opening that could never be
    /// compared is an error naming it: a rule that quietly matched nothing would report
    /// automation as the user's own time.
    pub fn from_config(config: Option<&Value>) -> Result<Self> {
        const INVALID: &str = "invalid \"automated_prompts\" configuration";
        let block = match config {
            None | Some(Value::Null) => return Ok(Self::default()),
            Some(Value::Object(block)) => block,
            Some(_) => {
                bail!("{INVALID}: expected an object such as {{\"pi\": [\"[nightly]\"]}}")
            }
        };
        if let Some(unknown) = block.keys().find(|key| *key != "pi") {
            bail!("{INVALID}: unknown key \"{unknown}\" (only pi is supported)");
        }
        let items = match block.get("pi") {
            None | Some(Value::Null) => return Ok(Self::default()),
            Some(Value::Array(items)) => items,
            Some(_) => bail!("{INVALID}: \"pi\" must be a list of strings"),
        };
        if items.len() > MAX_PREFIXES {
            bail!("{INVALID}: \"pi\" has more than {MAX_PREFIXES} entries");
        }
        let mut pi = Vec::new();
        for (index, item) in items.iter().enumerate() {
            let Some(text) = item.as_str() else {
                bail!("{INVALID}: \"pi\"[{index}] must be a string");
            };
            // Messages are compared without their leading whitespace.
            let text = text.trim_start();
            if text.is_empty() {
                bail!("{INVALID}: \"pi\"[{index}] is empty, which would match every message");
            }
            if text.len() > MAX_PROMPT_PREFIX_BYTES {
                bail!("{INVALID}: \"pi\"[{index}] is longer than {MAX_PROMPT_PREFIX_BYTES} bytes");
            }
            pi.push(text.to_string());
        }
        // Order and repetition change nothing, so they must not cost a re-read either.
        pi.sort();
        pi.dedup();
        Ok(Self { pi })
    }

    /// Whether a Pi message starting with `opening` is one of the user's automations.
    pub fn matches_pi(&self, opening: &str) -> bool {
        let opening = opening.trim_start();
        self.pi.iter().any(|prefix| opening.starts_with(prefix))
    }

    /// What a cached Pi parse depends on, because prompts are counted while parsing. Empty
    /// without rules, and a digest otherwise so the cache does not hold the text.
    pub fn pi_fingerprint(&self) -> String {
        if self.pi.is_empty() {
            return String::new();
        }
        let mut digest = Sha256::new();
        for prefix in &self.pi {
            digest.update((prefix.len() as u64).to_le_bytes());
            digest.update(prefix.as_bytes());
        }
        let bytes = digest.finalize();
        let short: String = bytes[..8]
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        format!(":prompts:{short}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn rules(value: Value) -> AutomatedPrompts {
        AutomatedPrompts::from_config(Some(&value)).unwrap()
    }

    #[test]
    fn openings_are_literal_anchored_and_ignore_leading_whitespace() {
        let rules = rules(json!({"pi": ["Bot: ", "  [nightly]"]}));
        assert!(rules.matches_pi("Bot: run the checks"));
        assert!(rules.matches_pi("\n [nightly] build"));
        assert!(!rules.matches_pi("bot: run the checks"));
        assert!(!rules.matches_pi("Why did Bot: say that?"));
        assert!(!AutomatedPrompts::default().matches_pi("anything"));
    }

    #[test]
    fn the_fingerprint_follows_the_rules_and_not_their_order() {
        assert_eq!("", rules(json!({"pi": []})).pi_fingerprint());
        let one = rules(json!({"pi": ["a", "b"]})).pi_fingerprint();
        assert_eq!(one, rules(json!({"pi": ["b", "a", "a"]})).pi_fingerprint());
        assert_ne!(one, rules(json!({"pi": ["ab"]})).pi_fingerprint());
    }

    #[test]
    fn a_rule_that_cannot_work_is_refused_by_name() {
        for (value, expected) in [
            (json!(["Bot:"]), "expected an object"),
            (json!({"claude": ["Bot:"]}), "claude"),
            (json!({"pi": "Bot:"}), "list of strings"),
            (json!({"pi": ["ok", 3]}), "[1]"),
            (json!({"pi": ["  "]}), "empty"),
            (json!({"pi": ["x".repeat(65)]}), "64 bytes"),
            (json!({"pi": vec!["x"; 65]}), "more than 64"),
        ] {
            let error = format!(
                "{:#}",
                AutomatedPrompts::from_config(Some(&value)).unwrap_err()
            );
            assert!(error.contains("automated_prompts"), "{error}");
            assert!(error.contains(expected), "{error}");
        }
    }
}
