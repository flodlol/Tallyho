//! Two Tallyho instances on one machine: discover each other over mDNS,
//! link with matching codes, and pull usage. Run with:
//!   cargo test -p tallyho-core --test lan -- --ignored --nocapture

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tallyho_core::{db, lan::Lan};

fn temp_db(name: &str) -> std::path::PathBuf {
    let p = std::env::temp_dir().join(format!("tallyho-lan-test-{name}-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&p);
    db::open(&p).unwrap();
    p
}

fn wait<T>(what: &str, mut f: impl FnMut() -> Option<T>) -> T {
    let t = Instant::now();
    loop {
        if let Some(v) = f() {
            return v;
        }
        assert!(t.elapsed() < Duration::from_secs(30), "timed out waiting for {what}");
        std::thread::sleep(Duration::from_millis(200));
    }
}

#[test]
#[ignore = "needs a local network with mDNS; run with: cargo test -p tallyho-core --test lan -- --ignored"]
fn discover_link_and_sync() {
    let (da, dbb) = (temp_db("a"), temp_db("b"));
    // Device A has some usage of its own.
    {
        let c = rusqlite::Connection::open(&da).unwrap();
        for i in 0..5000 {
            c.execute(
                "INSERT INTO events(device,id,provider,account,session_id,model,ts,input,output,total,source)
                 VALUES('dev-a',?1,'claude','main','s1','claude-opus-5-5',?2,10,20,30,'test')",
                rusqlite::params![format!("e{i}"), 1_000_000 + i],
            )
            .unwrap();
        }
        c.execute("INSERT INTO session_meta(provider,session_id,title) VALUES('claude','s1','hello world')", []).unwrap();
        // An account that only lives on device A.
        c.execute(
            "INSERT INTO limits(id,provider,account,key,label,used_percent,resets_at,fetched_at) VALUES('claude:work:5h','claude','work','5h','5-hour',42.0,9999999999999,1)",
            [],
        )
        .unwrap();
    }
    let events = Arc::new(Mutex::new(Vec::<String>::new()));
    let ev = |log: Arc<Mutex<Vec<String>>>, who: &'static str| -> Box<dyn Fn(&str, &str) + Send + Sync> {
        Box::new(move |k, t| log.lock().unwrap().push(format!("{who}:{k}:{t}")))
    };
    let a = Lan::start(da.clone(), "dev-a".into(), "Desktop".into(), ev(events.clone(), "a")).unwrap();
    let b = Lan::start(dbb.clone(), "dev-b".into(), "MacBook".into(), ev(events.clone(), "b")).unwrap();

    // B sees A on the network.
    wait("discovery", || b.status().nearby.iter().any(|n| n.id == "dev-a").then_some(()));

    // B asks to link; A sees the request with the same code; A accepts.
    let code_b = b.link("dev-a").unwrap();
    let code_a = wait("pair request", || a.status().incoming.first().map(|p| p.code.clone()));
    assert_eq!(code_a, code_b, "both screens must show the same code");
    a.accept("dev-b").unwrap();
    wait("both linked", || (a.status().peers.len() == 1 && b.status().peers.len() == 1).then_some(()));

    // B pulls A's usage (more than one page).
    let n = b.sync_all();
    assert_eq!(n, 5000);
    let c = rusqlite::Connection::open(&dbb).unwrap();
    let count: i64 = c.query_row("SELECT COUNT(*) FROM events WHERE device='dev-a'", [], |r| r.get(0)).unwrap();
    let title: String = c.query_row("SELECT title FROM session_meta WHERE session_id='s1'", [], |r| r.get(0)).unwrap();
    assert_eq!(count, 5000);
    assert_eq!(title, "hello world");
    let pct: f64 = c.query_row("SELECT used_percent FROM limits WHERE id='claude:work:5h'", [], |r| r.get(0)).unwrap();
    assert_eq!(pct, 42.0, "limits of accounts on the other device come across");
    // Second sync only fetches what's new.
    assert_eq!(b.sync_all(), 0);
    println!("events: {:?}", events.lock().unwrap());
}
