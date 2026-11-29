//! `tally` - headless companion to the app: scan, inspect and export.
//!   tt scan | summary | limits | sessions [n] | projects | models | snapshot | reprice | sync

use tallyho_core::aggregate::{self, Filter};
use tallyho_core::snapshot::{human_tokens, human_until};
use tallyho_core::Engine;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("summary");
    let mut eng = Engine::open()?;
    match cmd {
        "scan" => {
            let t = std::time::Instant::now();
            let r = eng.scan()?;
            println!("{} new events, {} backfilled days/models in {:?}", r.new_events, r.backfilled, t.elapsed());
            for n in r.notes {
                println!("  note: {n}");
            }
        }
        "summary" => {
            eng.scan()?;
            for p in ["today", "week", "month", "all"] {
                let f = Filter { from: aggregate::period_start(p), ..Default::default() };
                let t = aggregate::totals(&eng.conn, &f)?;
                println!("{p:>6}: {:>9} tokens  ${:>9.2}  {:>6} msgs  {:>4} sessions", human_tokens(t.tokens), t.cost, t.messages, t.sessions);
            }
            println!();
            for g in aggregate::breakdown(&eng.conn, &Filter::default(), "account")? {
                println!("{:<24} {:>9}  ${:>9.2}", g.key, human_tokens(g.tokens), g.cost);
            }
            let first: Option<i64> = eng.conn.query_row("SELECT MIN(ts) FROM events", [], |r| r.get(0))?;
            if let Some(f) = first {
                println!("\nhistory since {}", chrono::DateTime::from_timestamp_millis(f).unwrap().format("%Y-%m-%d"));
            }
        }
        "limits" => {
            eng.scan()?;
            eng.refresh_limits()?;
            for l in tallyho_core::db::load_limits(&eng.conn)? {
                let reset = l.resets_at.map(|t| format!("resets in {}", human_until(t))).unwrap_or_default();
                match &l.error {
                    Some(e) => println!("{:<9} {:<10} {:<16} ERROR {e}", l.provider, l.account, l.label),
                    None => println!("{:<9} {:<10} {:<16} {:>5.1}%  {reset}  {}", l.provider, l.account, l.label, l.used_percent, l.detail.unwrap_or_default()),
                }
            }
        }
        "sessions" => {
            let n = args.get(1).and_then(|x| x.parse().ok()).unwrap_or(15);
            for s in aggregate::sessions(&eng.conn, &Filter::default(), n)? {
                println!(
                    "{:<8} {:<26} {:<18} {:>8} tok  ${:>7.2}  {:>5} msgs  {}",
                    s.provider,
                    s.project.unwrap_or_default().chars().take(26).collect::<String>(),
                    s.model.unwrap_or_default().chars().take(18).collect::<String>(),
                    human_tokens(s.tokens),
                    s.cost,
                    s.messages,
                    s.tok_per_s.map(|v| format!("{v:.0} tok/s")).unwrap_or_default()
                );
            }
        }
        "projects" | "models" | "devices" => {
            let by = cmd.trim_end_matches('s');
            for g in aggregate::breakdown(&eng.conn, &Filter::default(), by)?.into_iter().take(25) {
                println!("{:<40} {:>9}  ${:>9.2}  {:>4} sessions  [{}]", g.key, human_tokens(g.tokens), g.cost, g.sessions, g.providers);
            }
        }
        "snapshot" => {
            let (s, notes) = eng.tick(true)?;
            for n in &notes {
                println!("notification: {} — {}", n.title, n.body);
            }
            println!("{}", serde_json::to_string_pretty(&s)?);
            println!("written to {}", tallyho_core::paths::snapshot_path().display());
        }
        "prices" => {
            for g in aggregate::breakdown(&eng.conn, &Filter::default(), "model")? {
                let p = eng.pricing.lookup_with_source(&g.key);
                let desc = p
                    .map(|(p, src)| format!("${:.2} in / ${:.2} out per MTok  ({src})", p.input * 1e6, p.output * 1e6))
                    .unwrap_or_else(|| "no price".into());
                println!("{:<32} {:>9}  {desc}", g.key, human_tokens(g.tokens));
            }
        }
        "reprice" => println!("repriced {} events", eng.reprice()?),
        "sync" => {
            for n in eng.sync()? {
                println!("{n}");
            }
        }
        _ => eprintln!("usage: tally scan|summary|limits|sessions [n]|projects|models|devices|snapshot|reprice|sync"),
    }
    Ok(())
}
