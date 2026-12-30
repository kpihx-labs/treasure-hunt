//! Portable progression and rankings. Native filesystem storage is in the scores module.

use super::{Error, Run, Scope, Status, array, id, number};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

const RANKINGS_VERSION: u32 = 1;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RankingEntry {
    pub currency: u64,
    pub elapsed_ms: Option<u64>,
    pub turns: u64,
    pub fields_completed: u64,
    replay_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rankings {
    version: u32,
    scope: Scope,
    entries: Vec<RankingEntry>,
}

impl Rankings {
    pub fn new(scope: Scope) -> Self {
        Self {
            version: RANKINGS_VERSION,
            scope,
            entries: Vec::new(),
        }
    }

    pub fn from_json(scope: &Scope, json: &str) -> Result<Self, Error> {
        let rankings: Self = serde_json::from_str(json).map_err(|e| Error::Save(e.to_string()))?;
        if rankings.version != RANKINGS_VERSION || &rankings.scope != scope {
            return Err(Error::Save("ranking version or scope mismatch".into()));
        }
        Ok(rankings)
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }

    pub fn entries(&self) -> &[RankingEntry] {
        &self.entries
    }

    /// Returns whether a new entry made the configured leaderboard.
    pub fn record(&mut self, run: &Run) -> Result<bool, Error> {
        if run.scope() != &self.scope {
            return Err(Error::Save("ranking scope mismatch".into()));
        }
        let p = &run.progress;
        let policy = run.config.tuning("ranking");
        if p.status != Status::Won || policy.is_null() {
            return Ok(false);
        }
        let replay = run.save_json().map_err(|e| Error::Save(e.to_string()))?;
        let key = blake3::hash(replay.as_bytes()).to_hex().to_string();
        if self.entries.iter().any(|entry| entry.replay_id == key) {
            return Ok(false);
        }
        self.entries.push(RankingEntry {
            currency: p.currency,
            elapsed_ms: run.config.rule("timer_enabled").then_some(p.elapsed_ms),
            turns: p.turns,
            fields_completed: p.fields_completed,
            replay_id: key.clone(),
        });
        self.entries.sort_by(|a, b| {
            array(&policy["order"])
                .iter()
                .map(|criterion| match id(criterion) {
                    "currency_desc" => b.currency.cmp(&a.currency),
                    "elapsed_asc" => a.elapsed_ms.cmp(&b.elapsed_ms),
                    "turns_asc" => a.turns.cmp(&b.turns),
                    "fields_completed_desc" => b.fields_completed.cmp(&a.fields_completed),
                    _ => unreachable!("validated ranking criterion"),
                })
                .find(|&order| order != Ordering::Equal)
                .unwrap_or_else(|| a.replay_id.cmp(&b.replay_id))
        });
        self.entries.truncate(number(&policy["limit"]) as usize);
        Ok(self.entries.iter().any(|entry| entry.replay_id == key))
    }
}
