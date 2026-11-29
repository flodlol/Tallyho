//! Wi-Fi linking: devices on the same network find each other (mDNS,
//! `_tallyho._tcp`), link once with a 6-digit code shown on both screens, and
//! from then on pull each other's new usage every minute while they share a
//! network.
//!
//! Security: linking is an X25519 key exchange; both screens show a code
//! derived from the shared key, so a device in the middle would show a
//! different code. Every later request is signed (HMAC-SHA256 with a
//! timestamp) and every response is encrypted (ChaCha20-Poly1305) with that
//! key. Each device only ever serves its own usage.

use crate::db;
use crate::model::now_ms;
use anyhow::{anyhow, bail, Result};
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Nonce};
use hmac::{Hmac, Mac};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::io::Read;
use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use x25519_dalek::{PublicKey, StaticSecret};

const SERVICE: &str = "_tallyho._tcp.local.";
const PREFERRED_PORT: u16 = 47821;
const COLS: &str = "device,id,provider,account,session_id,project,model,ts,input,output,cache_read,cache_write,reasoning,total,cost,reported_cost,duration_ms,source";
const PAGE: i64 = 4000;

#[derive(Clone, Serialize)]
pub struct Nearby {
    pub id: String,
    pub name: String,
    pub addr: String,
    pub seen: i64,
}

#[derive(Clone, Serialize)]
pub struct Pending {
    pub id: String,
    pub name: String,
    pub code: String,
    #[serde(skip)]
    key: [u8; 32],
    #[serde(skip)]
    reply_to: String,
}

#[derive(Clone)]
struct Outgoing {
    name: String,
    code: String,
    key: [u8; 32],
    addr: String,
}

#[derive(Serialize)]
pub struct Peer {
    pub id: String,
    pub name: String,
    pub last_sync: Option<i64>,
    pub online: bool,
}

#[derive(Serialize)]
pub struct Status {
    pub id: String,
    pub name: String,
    pub port: u16,
    pub nearby: Vec<Nearby>,
    pub peers: Vec<Peer>,
    pub incoming: Vec<Pending>,
    pub outgoing: Vec<Value>,
    pub error: Option<String>,
}

struct Inner {
    db: PathBuf,
    id: String,
    name: Mutex<String>,
    port: u16,
    nearby: Mutex<HashMap<String, Nearby>>,
    incoming: Mutex<Vec<Pending>>,
    outgoing: Mutex<HashMap<String, Outgoing>>,
    on_event: Box<dyn Fn(&str, &str) + Send + Sync>,
    error: Mutex<Option<String>>,
}

#[derive(Clone)]
pub struct Lan(Arc<Inner>);

impl Lan {
    /// Starts the local server and network discovery. `on_event(kind, text)` is
    /// called for "pair-request", "linked" and "synced".
    pub fn start(db: PathBuf, id: String, name: String, on_event: Box<dyn Fn(&str, &str) + Send + Sync>) -> Result<Lan> {
        let server = tiny_http::Server::http(("0.0.0.0", PREFERRED_PORT))
            .or_else(|_| tiny_http::Server::http(("0.0.0.0", 0)))
            .map_err(|e| anyhow!("can't open a local port: {e}"))?;
        let port = server.server_addr().to_ip().map(|a| a.port()).unwrap_or(PREFERRED_PORT);
        let lan = Lan(Arc::new(Inner {
            db,
            id,
            name: Mutex::new(name),
            port,
            nearby: Mutex::new(HashMap::new()),
            incoming: Mutex::new(Vec::new()),
            outgoing: Mutex::new(HashMap::new()),
            on_event,
            error: Mutex::new(None),
        }));
        let me = lan.clone();
        std::thread::spawn(move || {
            for req in server.incoming_requests() {
                me.handle(req);
            }
        });
        if let Err(e) = lan.discover() {
            *lan.0.error.lock().unwrap() = Some(format!("Network discovery is off: {e}"));
        }
        Ok(lan)
    }

    pub fn set_name(&self, name: &str) {
        *self.0.name.lock().unwrap() = name.to_string();
    }

    fn conn(&self) -> Result<Connection> {
        let c = Connection::open(&self.0.db)?;
        c.busy_timeout(Duration::from_secs(5))?;
        c.execute_batch(db::SCHEMA)?;
        Ok(c)
    }

    // ------------------------------------------------------------------ discovery
    fn discover(&self) -> Result<()> {
        let mdns = mdns_sd::ServiceDaemon::new()?;
        let host = format!("tallyho-{}.local.", self.0.id.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>());
        let name = self.0.name.lock().unwrap().clone();
        let props = [("id", self.0.id.as_str()), ("name", name.as_str()), ("v", "1")];
        let info = mdns_sd::ServiceInfo::new(SERVICE, &self.0.id, &host, "", self.0.port, &props[..])?.enable_addr_auto();
        mdns.register(info)?;
        let rx = mdns.browse(SERVICE)?;
        let me = self.clone();
        std::thread::spawn(move || {
            let _keep = mdns; // keep the daemon alive with this thread
            while let Ok(ev) = rx.recv() {
                match ev {
                    mdns_sd::ServiceEvent::ServiceResolved(info) => {
                        let Some(id) = info.get_property_val_str("id").map(String::from) else { continue };
                        if id == me.0.id {
                            continue;
                        }
                        let name = info.get_property_val_str("name").unwrap_or(&id).to_string();
                        // The server listens on IPv4; link-local IPv6 needs a scope id we don't track.
                        let ip = info.get_addresses().iter().copied().find(|a| matches!(a, IpAddr::V4(v) if !v.is_unspecified()));
                        if let Some(ip) = ip {
                            let addr = SocketAddr::new(ip, info.get_port()).to_string();
                            me.0.nearby.lock().unwrap().insert(id.clone(), Nearby { id, name, addr, seen: now_ms() });
                        }
                    }
                    mdns_sd::ServiceEvent::ServiceRemoved(_, full) => {
                        let id = full.split('.').next().unwrap_or("").to_string();
                        me.0.nearby.lock().unwrap().remove(&id);
                    }
                    _ => {}
                }
            }
        });
        Ok(())
    }

    // ------------------------------------------------------------------ status + actions
    pub fn status(&self) -> Status {
        let nearby: Vec<Nearby> = self.0.nearby.lock().unwrap().values().cloned().collect();
        let peers = self
            .conn()
            .and_then(|c| {
                let mut st = c.prepare("SELECT id, name, last_sync FROM peers ORDER BY name")?;
                let rows = st
                    .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, Option<i64>>(2)?)))?
                    .filter_map(|r| r.ok())
                    .map(|(id, name, last_sync)| Peer { online: nearby.iter().any(|n| n.id == id), id, name, last_sync })
                    .collect();
                Ok(rows)
            })
            .unwrap_or_default();
        Status {
            id: self.0.id.clone(),
            name: self.0.name.lock().unwrap().clone(),
            port: self.0.port,
            nearby,
            peers,
            incoming: self.0.incoming.lock().unwrap().clone(),
            outgoing: self
                .0
                .outgoing
                .lock()
                .unwrap()
                .iter()
                .map(|(id, o)| json!({ "id": id, "name": o.name, "code": o.code }))
                .collect(),
            error: self.0.error.lock().unwrap().clone(),
        }
    }

    /// Starts linking with a nearby device. Returns the code to compare.
    pub fn link(&self, peer_id: &str) -> Result<String> {
        let target = self.0.nearby.lock().unwrap().get(peer_id).cloned().ok_or_else(|| anyhow!("That device isn't on this network right now."))?;
        let secret = StaticSecret::random();
        let public = PublicKey::from(&secret);
        let body = json!({
            "id": self.0.id, "name": *self.0.name.lock().unwrap(), "port": self.0.port,
            "pub": B64.encode(public.as_bytes()),
        });
        let resp: Value = agent()
            .post(&format!("http://{}/v1/pair/start", target.addr))
            .send_json(body)
            .map_err(|e| anyhow!("Couldn't reach {}: {e}", target.name))?
            .into_json()?;
        let their: [u8; 32] = B64.decode(resp["pub"].as_str().unwrap_or(""))?.try_into().map_err(|_| anyhow!("bad key"))?;
        let shared = secret.diffie_hellman(&PublicKey::from(their));
        let key = derive_key(shared.as_bytes(), &self.0.id, peer_id);
        let code = code_for(&key);
        self.0.outgoing.lock().unwrap().insert(
            peer_id.to_string(),
            Outgoing { name: target.name.clone(), code: code.clone(), key, addr: target.addr.clone() },
        );
        Ok(code)
    }

    /// Accepts an incoming link request (the codes matched).
    pub fn accept(&self, peer_id: &str) -> Result<()> {
        let p = {
            let mut inc = self.0.incoming.lock().unwrap();
            let i = inc.iter().position(|p| p.id == peer_id).ok_or_else(|| anyhow!("That request expired. Start linking again."))?;
            inc.remove(i)
        };
        let proof = sign(&p.key, "confirm", 0);
        agent()
            .post(&format!("http://{}/v1/pair/confirm", p.reply_to))
            .send_json(json!({ "id": self.0.id, "name": *self.0.name.lock().unwrap(), "proof": proof }))
            .map_err(|e| anyhow!("Couldn't reach {}: {e}", p.name))?;
        self.save_peer(&p.id, &p.name, &p.key, &p.reply_to)?;
        (self.0.on_event)("linked", &p.name);
        Ok(())
    }

    pub fn decline(&self, peer_id: &str) {
        self.0.incoming.lock().unwrap().retain(|p| p.id != peer_id);
        self.0.outgoing.lock().unwrap().remove(peer_id);
    }

    /// Forgets a linked device (its already-synced history stays).
    pub fn unlink(&self, peer_id: &str) -> Result<()> {
        self.conn()?.execute("DELETE FROM peers WHERE id=?1", [peer_id])?;
        Ok(())
    }

    fn save_peer(&self, id: &str, name: &str, key: &[u8; 32], addr: &str) -> Result<()> {
        let c = self.conn()?;
        c.execute(
            "INSERT INTO peers(id, name, key, addr, cursor) VALUES(?1,?2,?3,?4,0)
             ON CONFLICT(id) DO UPDATE SET name=?2, key=?3, addr=?4",
            params![id, name, &key[..], addr],
        )?;
        c.execute("INSERT OR REPLACE INTO devices(id,name,synced_at) VALUES(?1,?2,NULL)", params![id, name])?;
        Ok(())
    }

    // ------------------------------------------------------------------ sync (pull)
    /// Pulls new usage from every linked device that is on the network now.
    /// Returns how many events were imported.
    pub fn sync_all(&self) -> usize {
        let peers: Vec<(String, String, Vec<u8>, String, i64)> = match self.conn().and_then(|c| {
            let mut st = c.prepare("SELECT id, name, key, addr, cursor FROM peers")?;
            let rows = st
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))?
                .filter_map(|r| r.ok())
                .collect();
            Ok(rows)
        }) {
            Ok(p) => p,
            Err(_) => return 0,
        };
        let mut total = 0;
        for (id, name, key, stored_addr, cursor) in peers {
            let Ok(key): Result<[u8; 32], _> = key.try_into() else { continue };
            let addr = self.0.nearby.lock().unwrap().get(&id).map(|n| n.addr.clone()).unwrap_or(stored_addr);
            match self.pull(&id, &key, &addr, cursor) {
                Ok(n) => {
                    total += n;
                    if let Ok(c) = self.conn() {
                        let _ = c.execute("UPDATE peers SET last_sync=?2, addr=?3 WHERE id=?1", params![id, now_ms(), addr]);
                    }
                }
                Err(_) => { /* not on this network right now */ }
            }
            let _ = name;
        }
        if total > 0 {
            (self.0.on_event)("synced", &total.to_string());
        }
        total
    }

    fn pull(&self, peer: &str, key: &[u8; 32], addr: &str, mut cursor: i64) -> Result<usize> {
        let mut n = 0;
        loop {
            let path = format!("/v1/events?since={cursor}");
            let ts = now_ms();
            let resp = agent()
                .get(&format!("http://{addr}{path}"))
                .set("X-Tallyho-Peer", &self.0.id)
                .set("X-Tallyho-Ts", &ts.to_string())
                .set("X-Tallyho-Sig", &sign(key, &path, ts))
                .call()?;
            let body: Value = serde_json::from_slice(&open_box(key, &resp.into_string()?)?)?;
            let rows = body["rows"].as_array().cloned().unwrap_or_default();
            let next = body["next"].as_i64().unwrap_or(cursor);
            let mut c = self.conn()?;
            let tx = c.transaction()?;
            {
                let mut ins = tx.prepare_cached(&format!(
                    "INSERT OR REPLACE INTO events({COLS}) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18)"
                ))?;
                for r in &rows {
                    let vals: Vec<rusqlite::types::Value> = r.as_array().map(|a| a.iter().map(to_sql).collect()).unwrap_or_default();
                    // Only accept the peer's own usage.
                    if vals.len() != 18 || !matches!(&vals[0], rusqlite::types::Value::Text(d) if d == peer) {
                        continue;
                    }
                    ins.execute(rusqlite::params_from_iter(vals))?;
                    n += 1;
                }
                for m in body["metas"].as_array().into_iter().flatten() {
                    tx.execute(
                        "INSERT OR IGNORE INTO session_meta(provider, session_id, title, branch) VALUES(?1,?2,?3,?4)",
                        params![m[0].as_str(), m[1].as_str(), m[2].as_str(), m[3].as_str()],
                    )?;
                }
                if let Ok(limits) = serde_json::from_value::<Vec<crate::model::Limit>>(body["limits"].clone()) {
                    db::merge_limits(&tx, &limits)?;
                }
                if let Some(name) = body["name"].as_str() {
                    tx.execute("UPDATE peers SET name=?2 WHERE id=?1", params![peer, name])?;
                    tx.execute("INSERT OR REPLACE INTO devices(id,name,synced_at) VALUES(?1,?2,?3)", params![peer, name, now_ms()])?;
                }
                tx.execute("UPDATE peers SET cursor=?2 WHERE id=?1", params![peer, next])?;
            }
            tx.commit()?;
            if rows.len() < PAGE as usize || next <= cursor {
                return Ok(n);
            }
            cursor = next;
        }
    }

    // ------------------------------------------------------------------ server
    fn handle(&self, mut req: tiny_http::Request) {
        let url = req.url().to_string();
        let remote = req.remote_addr().map(|a| a.ip());
        let mut body = String::new();
        let _ = req.as_reader().take(1 << 20).read_to_string(&mut body);
        let header = |name: &'static str| req.headers().iter().find(|h| h.field.equiv(name)).map(|h| h.value.as_str().to_string());
        let (peer, ts, sig) = (header("X-Tallyho-Peer"), header("X-Tallyho-Ts"), header("X-Tallyho-Sig"));
        let result: Result<String> = match (req.method(), url.split('?').next().unwrap_or("")) {
            (tiny_http::Method::Get, "/v1/hello") => Ok(json!({ "id": self.0.id, "name": *self.0.name.lock().unwrap() }).to_string()),
            (tiny_http::Method::Post, "/v1/pair/start") => self.on_pair_start(&body, remote),
            (tiny_http::Method::Post, "/v1/pair/confirm") => self.on_pair_confirm(&body),
            (tiny_http::Method::Get, "/v1/events") => self.on_events(&url, peer, ts, sig),
            _ => Err(anyhow!("not found")),
        };
        let resp = match result {
            Ok(b) => tiny_http::Response::from_string(b).with_status_code(200),
            Err(e) => tiny_http::Response::from_string(e.to_string()).with_status_code(400),
        };
        let _ = req.respond(resp);
    }

    fn on_pair_start(&self, body: &str, remote: Option<IpAddr>) -> Result<String> {
        let v: Value = serde_json::from_str(body)?;
        let id = v["id"].as_str().ok_or_else(|| anyhow!("missing id"))?.to_string();
        let name = v["name"].as_str().unwrap_or(&id).to_string();
        let port = v["port"].as_u64().unwrap_or(PREFERRED_PORT as u64) as u16;
        let their: [u8; 32] = B64.decode(v["pub"].as_str().unwrap_or(""))?.try_into().map_err(|_| anyhow!("bad key"))?;
        let secret = StaticSecret::random();
        let public = PublicKey::from(&secret);
        let key = derive_key(secret.diffie_hellman(&PublicKey::from(their)).as_bytes(), &id, &self.0.id);
        let code = code_for(&key);
        let reply_to = remote.map(|ip| SocketAddr::new(ip, port).to_string()).unwrap_or_default();
        {
            let mut inc = self.0.incoming.lock().unwrap();
            inc.retain(|p| p.id != id);
            inc.push(Pending { id, name: name.clone(), code, key, reply_to });
        }
        (self.0.on_event)("pair-request", &name);
        Ok(json!({ "id": self.0.id, "name": *self.0.name.lock().unwrap(), "pub": B64.encode(public.as_bytes()) }).to_string())
    }

    fn on_pair_confirm(&self, body: &str) -> Result<String> {
        let v: Value = serde_json::from_str(body)?;
        let id = v["id"].as_str().ok_or_else(|| anyhow!("missing id"))?;
        let out = self.0.outgoing.lock().unwrap().get(id).cloned().ok_or_else(|| anyhow!("no link in progress"))?;
        if v["proof"].as_str() != Some(sign(&out.key, "confirm", 0).as_str()) {
            bail!("wrong proof");
        }
        let name = v["name"].as_str().unwrap_or(&out.name).to_string();
        self.save_peer(id, &name, &out.key, &out.addr)?;
        self.0.outgoing.lock().unwrap().remove(id);
        (self.0.on_event)("linked", &name);
        Ok("ok".into())
    }

    fn on_events(&self, url: &str, peer: Option<String>, ts: Option<String>, sig: Option<String>) -> Result<String> {
        let peer = peer.ok_or_else(|| anyhow!("unsigned"))?;
        let ts: i64 = ts.and_then(|t| t.parse().ok()).ok_or_else(|| anyhow!("unsigned"))?;
        if (now_ms() - ts).abs() > 5 * 60_000 {
            bail!("clock skew too large");
        }
        let c = self.conn()?;
        let key: Vec<u8> = c
            .query_row("SELECT key FROM peers WHERE id=?1", [&peer], |r| r.get(0))
            .optional()?
            .ok_or_else(|| anyhow!("not linked"))?;
        let key: [u8; 32] = key.try_into().map_err(|_| anyhow!("bad key"))?;
        if sig.as_deref() != Some(sign(&key, url, ts).as_str()) {
            bail!("bad signature");
        }
        let since: i64 = url.split("since=").nth(1).and_then(|s| s.split('&').next()).and_then(|s| s.parse().ok()).unwrap_or(0);
        let mut st = c.prepare(&format!("SELECT rowid, {COLS} FROM events WHERE device=?1 AND rowid>?2 ORDER BY rowid LIMIT ?3"))?;
        let mut next = since;
        let mut rows = Vec::new();
        let mut sessions = std::collections::HashSet::new();
        let mut q = st.query(params![self.0.id, since, PAGE])?;
        while let Some(r) = q.next()? {
            next = r.get(0)?;
            let vals: Vec<Value> = (1..=18).map(|i| from_sql(r.get_ref(i).ok())).collect();
            if let (Some(p), Some(s)) = (vals[2].as_str(), vals[4].as_str()) {
                sessions.insert((p.to_string(), s.to_string()));
            }
            rows.push(Value::Array(vals));
        }
        let mut metas = Vec::new();
        for (p, s) in sessions {
            if let Ok(Some((t, b))) = c
                .query_row("SELECT title, branch FROM session_meta WHERE provider=?1 AND session_id=?2", [&p, &s], |r| {
                    Ok((r.get::<_, Option<String>>(0)?, r.get::<_, Option<String>>(1)?))
                })
                .optional()
            {
                metas.push(json!([p, s, t, b]));
            }
        }
        // This device's view of every account's limits, so accounts that only live here show up there too.
        let limits: Vec<crate::model::Limit> = db::load_limits(&c)?.into_iter().filter(|l| l.key != "_status" && l.error.is_none()).collect();
        let body = json!({ "rows": rows, "next": next, "metas": metas, "limits": limits, "name": *self.0.name.lock().unwrap() });
        seal_box(&key, body.to_string().as_bytes())
    }
}

// ---------------------------------------------------------------------- crypto + helpers
fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new().timeout(Duration::from_secs(20)).build()
}

fn derive_key(shared: &[u8], a: &str, b: &str) -> [u8; 32] {
    let (lo, hi) = if a < b { (a, b) } else { (b, a) };
    let mut h = Sha256::new();
    h.update(b"tallyho-lan-v1");
    h.update(shared);
    h.update(lo.as_bytes());
    h.update(hi.as_bytes());
    h.finalize().into()
}

fn code_for(key: &[u8; 32]) -> String {
    let d = Sha256::digest([b"code".as_slice(), key].concat());
    let n = u32::from_be_bytes([d[0], d[1], d[2], d[3]]) % 1_000_000;
    format!("{:03} {:03}", n / 1000, n % 1000)
}

fn sign(key: &[u8; 32], what: &str, ts: i64) -> String {
    let mut m = <Hmac<Sha256> as Mac>::new_from_slice(key).expect("hmac key");
    m.update(format!("{what}\n{ts}").as_bytes());
    m.finalize().into_bytes().iter().map(|b| format!("{b:02x}")).collect()
}

fn seal_box(key: &[u8; 32], plain: &[u8]) -> Result<String> {
    let mut nonce = [0u8; 12];
    getrandom::getrandom(&mut nonce).map_err(|e| anyhow!("{e}"))?;
    let ct = ChaCha20Poly1305::new(key.into()).encrypt(Nonce::from_slice(&nonce), plain).map_err(|_| anyhow!("encrypt"))?;
    Ok(B64.encode([nonce.as_slice(), &ct].concat()))
}

fn open_box(key: &[u8; 32], text: &str) -> Result<Vec<u8>> {
    let raw = B64.decode(text.trim())?;
    if raw.len() < 12 {
        bail!("short");
    }
    ChaCha20Poly1305::new(key.into()).decrypt(Nonce::from_slice(&raw[..12]), &raw[12..]).map_err(|_| anyhow!("decrypt"))
}

fn from_sql(v: Option<rusqlite::types::ValueRef<'_>>) -> Value {
    use rusqlite::types::ValueRef::*;
    match v {
        Some(Integer(i)) => json!(i),
        Some(Real(f)) => json!(f),
        Some(Text(t)) => json!(String::from_utf8_lossy(t)),
        _ => Value::Null,
    }
}

fn to_sql(v: &Value) -> rusqlite::types::Value {
    use rusqlite::types::Value as V;
    match v {
        Value::Number(n) if n.is_i64() => V::Integer(n.as_i64().unwrap()),
        Value::Number(n) => V::Real(n.as_f64().unwrap_or(0.0)),
        Value::String(s) => V::Text(s.clone()),
        _ => V::Null,
    }
}
