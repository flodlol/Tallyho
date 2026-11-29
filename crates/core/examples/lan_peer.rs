//! A stand-in second device for trying Wi-Fi linking on one machine:
//!   cargo run -p tallyho-core --example lan_peer
//! It appears as "Test laptop", accepts link requests automatically, and
//! serves a little fake usage.

use std::time::Duration;
use tallyho_core::{db, lan::Lan};

fn main() -> anyhow::Result<()> {
    let path = std::env::temp_dir().join("tallyho-lan-peer.db");
    let _ = std::fs::remove_file(&path);
    let c = db::open(&path)?;
    let now = tallyho_core::model::now_ms();
    for i in 0..300 {
        c.execute(
            "INSERT INTO events(device,id,provider,account,session_id,model,ts,input,output,cache_read,total,cost,source)
             VALUES('test-laptop',?1,'claude','main','laptop-s1','claude-opus-5-5',?2,40,900,120000,120940,0.08,'test')",
            rusqlite::params![format!("t{i}"), now - (300 - i) * 60_000],
        )?;
    }
    c.execute("INSERT INTO session_meta(provider,session_id,title,branch) VALUES('claude','laptop-s1','A session from the test laptop','main')", [])?;
    let lan = Lan::start(path, "test-laptop".into(), "Test laptop".into(), Box::new(|k, t| println!("event: {k} {t}")))?;
    println!("Test laptop is on the network. Click Link next to it in Tallyho.");
    loop {
        let s = lan.status();
        for r in s.incoming {
            println!("request from {} with code {}; accepting", r.name, r.code);
            lan.accept(&r.id)?;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}
