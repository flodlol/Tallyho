//! API-rate pricing. Prices come from LiteLLM's public model price list
//! (the same source ccusage uses), cached for a day, with user overrides and
//! family fallbacks for models the list doesn't know yet.

use crate::config::PriceOverride;
use crate::model::Event;
use crate::paths;
use std::collections::{BTreeMap, HashMap};

const LITELLM_URL: &str =
    "https://raw.githubusercontent.com/BerriAI/litellm/main/model_prices_and_context_window.json";

/// USD per token.
#[derive(Debug, Clone, Copy)]
pub struct Price {
    pub input: f64,
    pub output: f64,
    pub cache_read: f64,
    pub cache_write: f64,
}

impl Price {
    fn per_mtok(i: f64, o: f64, cr: f64, cw: f64) -> Price {
        Price { input: i / 1e6, output: o / 1e6, cache_read: cr / 1e6, cache_write: cw / 1e6 }
    }
}

pub struct Pricing {
    table: HashMap<String, Price>,
    overrides: Vec<(String, Price)>,
}

impl Pricing {
    pub fn load(overrides: &BTreeMap<String, PriceOverride>, allow_network: bool) -> Pricing {
        let cache = paths::data_dir().join("litellm-prices.json");
        let stale = std::fs::metadata(&cache)
            .and_then(|m| m.modified())
            .map(|t| t.elapsed().map(|e| e.as_secs() > 86_400).unwrap_or(true))
            .unwrap_or(true);
        if stale && allow_network {
            if let Ok(resp) = ureq::get(LITELLM_URL).timeout(std::time::Duration::from_secs(20)).call() {
                if let Ok(body) = resp.into_string() {
                    if serde_json::from_str::<serde_json::Value>(&body).is_ok() {
                        let _ = std::fs::write(&cache, body);
                    }
                }
            }
        }
        let mut table = HashMap::new();
        if let Ok(text) = std::fs::read_to_string(&cache) {
            if let Ok(serde_json::Value::Object(map)) = serde_json::from_str(&text) {
                for (k, v) in map {
                    let g = |f: &str| v.get(f).and_then(|x| x.as_f64());
                    if let (Some(i), Some(o)) = (g("input_cost_per_token"), g("output_cost_per_token")) {
                        table.insert(
                            k.to_lowercase(),
                            Price {
                                input: i,
                                output: o,
                                cache_read: g("cache_read_input_token_cost").unwrap_or(i * 0.1),
                                cache_write: g("cache_creation_input_token_cost").unwrap_or(i * 1.25),
                            },
                        );
                    }
                }
            }
        }
        let mut ov: Vec<(String, Price)> = overrides
            .iter()
            .map(|(k, p)| {
                (
                    k.to_lowercase(),
                    Price::per_mtok(
                        p.input,
                        p.output,
                        p.cache_read.unwrap_or(p.input * 0.1),
                        p.cache_write.unwrap_or(p.input * 1.25),
                    ),
                )
            })
            .collect();
        ov.sort_by(|a, b| b.0.len().cmp(&a.0.len()));
        Pricing { table, overrides: ov }
    }

    pub fn known_models(&self) -> usize {
        self.table.len()
    }

    pub fn lookup(&self, model: &str) -> Option<Price> {
        self.lookup_with_source(model).map(|(p, _)| p)
    }

    /// Price plus where it came from: "override", "litellm" or "estimate".
    pub fn lookup_with_source(&self, model: &str) -> Option<(Price, &'static str)> {
        let m = model.to_lowercase();
        let m = m.rsplit('/').next().unwrap_or(&m).to_string();
        for (k, p) in &self.overrides {
            if m.starts_with(k.as_str()) {
                return Some((*p, "override"));
            }
        }
        if let Some(p) = self.table.get(&m) {
            return Some((*p, "litellm"));
        }
        for prefix in ["anthropic/", "openai/", "gemini/", "vertex_ai/", "openrouter/", "moonshot/"] {
            if let Some(p) = self.table.get(&format!("{prefix}{m}")) {
                return Some((*p, "litellm"));
            }
        }
        // Dated variants: "claude-sonnet-4-5-20250929" vs "claude-sonnet-4-5".
        let mut best: Option<(&String, &Price)> = None;
        for (k, p) in &self.table {
            if !k.contains('/') && (m.starts_with(k.as_str()) || k.starts_with(m.as_str())) {
                if best.map(|(bk, _)| k.len() > bk.len()).unwrap_or(true) {
                    best = Some((k, p));
                }
            }
        }
        if let Some((_, p)) = best {
            return Some((*p, "litellm"));
        }
        family_fallback(&m).map(|p| (p, "estimate"))
    }

    pub fn cost(&self, e: &Event) -> Option<f64> {
        if e.total_override.is_some() && e.input + e.output + e.cache_read + e.cache_write == 0 {
            return None; // backfilled totals have no input/output split
        }
        let p = self.lookup(e.model.as_deref()?)?;
        Some(
            e.input as f64 * p.input
                + e.output as f64 * p.output
                + e.cache_read as f64 * p.cache_read
                + e.cache_write as f64 * p.cache_write,
        )
    }
}

/// Rough list prices per family, for models newer than the price list.
fn family_fallback(m: &str) -> Option<Price> {
    let p = if m.contains("opus") {
        Price::per_mtok(5.0, 25.0, 0.5, 6.25)
    } else if m.contains("sonnet") {
        Price::per_mtok(3.0, 15.0, 0.3, 3.75)
    } else if m.contains("haiku") {
        Price::per_mtok(1.0, 5.0, 0.1, 1.25)
    } else if m.starts_with("gpt-") || m.starts_with("o3") || m.starts_with("o4") || m.contains("codex") {
        Price::per_mtok(1.25, 10.0, 0.125, 0.0)
    } else if m.contains("gemini") && m.contains("flash") {
        Price::per_mtok(0.3, 2.5, 0.03, 0.0)
    } else if m.contains("gemini") {
        Price::per_mtok(1.25, 10.0, 0.125, 0.0)
    } else {
        return None;
    };
    Some(p)
}
