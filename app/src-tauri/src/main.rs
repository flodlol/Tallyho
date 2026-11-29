#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Tallyho: tray / menu-bar app + dashboard window. A background
//! thread rescans local logs every minute (limits every 5 minutes), syncs,
//! writes the widget snapshot and refreshes the tray.

use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};
use tallyho_core::aggregate::{self, Filter};
use tallyho_core::config::Config;
use tallyho_core::snapshot::{human_tokens, Snapshot};
use tallyho_core::Engine;

struct App {
    eng: Arc<Mutex<Engine>>,
}

type Res<T> = Result<T, String>;

fn e<E: std::fmt::Display>(x: E) -> String {
    x.to_string()
}

#[tauri::command]
fn dashboard(st: State<App>, filter: Filter, bucket: String, group: String) -> Res<Value> {
    let eng = st.eng.lock().map_err(e)?;
    let c = &eng.conn;
    // The calendar heatmap always covers the last year of the same filter.
    let mut heat_f = filter.clone();
    heat_f.from = Some(aggregate::period_start("today").unwrap_or(0) - 371 * 86_400_000);
    heat_f.to = None;
    let first: Option<i64> = c.query_row("SELECT MIN(ts) FROM events", [], |r| r.get(0)).map_err(e)?;
    Ok(json!({
        "totals": aggregate::totals(c, &filter).map_err(e)?,
        "series": aggregate::series(c, &filter, &bucket, &group).map_err(e)?,
        "heat_days": aggregate::heatmap_days(c, &heat_f).map_err(e)?,
        "heat_hours": aggregate::heatmap_hours(c, &filter).map_err(e)?,
        "projects": aggregate::breakdown(c, &filter, "project").map_err(e)?,
        "models": aggregate::breakdown(c, &filter, "model").map_err(e)?,
        "accounts": aggregate::breakdown(c, &filter, "account").map_err(e)?,
        "devices": aggregate::devices(c).map_err(e)?,
        "first_event": first,
    }))
}

#[tauri::command]
fn sessions(st: State<App>, filter: Filter, limit: i64) -> Res<Value> {
    let eng = st.eng.lock().map_err(e)?;
    Ok(json!(aggregate::sessions(&eng.conn, &filter, limit).map_err(e)?))
}

#[tauri::command]
fn session_calls(st: State<App>, provider: String, device: String, session_id: String) -> Res<Value> {
    let eng = st.eng.lock().map_err(e)?;
    Ok(json!(aggregate::session_calls(&eng.conn, &provider, &device, &session_id).map_err(e)?))
}

#[tauri::command]
fn providers(st: State<App>) -> Res<Value> {
    let eng = st.eng.lock().map_err(e)?;
    Ok(json!(tallyho_core::providers::status(&eng.conn, &eng.cfg)))
}

/// Looks for Claude accounts that aren't configured yet and adds them.
#[tauri::command]
fn detect_accounts(app: AppHandle, st: State<App>) -> Res<Vec<String>> {
    let added = {
        let mut eng = st.eng.lock().map_err(e)?;
        let added = eng.cfg.detect_new_accounts();
        eng.cfg.save().map_err(e)?;
        added
    };
    if !added.is_empty() {
        let eng = st.eng.clone();
        std::thread::spawn(move || cycle(&app, &eng, true));
    }
    Ok(added)
}

#[tauri::command]
fn rename_account(app: AppHandle, st: State<App>, provider: String, old: String, new: String) -> Res<()> {
    st.eng.lock().map_err(e)?.rename_account(&provider, &old, &new).map_err(e)?;
    let eng = st.eng.clone();
    std::thread::spawn(move || cycle(&app, &eng, false));
    Ok(())
}

#[tauri::command]
fn app_info() -> Value {
    json!({
        "name": "Tallyho",
        "version": env!("CARGO_PKG_VERSION"),
        "repo": REPO,
        "data_dir": tallyho_core::paths::data_dir(),
        "os": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
    })
}

#[tauri::command]
async fn check_update() -> Value {
    let info = tauri::async_runtime::spawn_blocking(|| tallyho_core::providers::check_update(REPO, env!("CARGO_PKG_VERSION")))
        .await
        .ok();
    json!(info)
}

const REPO: &str = "flodlol/tallyho";

/// GitHub stars for the About page (None when offline).
#[tauri::command]
async fn repo_stars() -> Option<u64> {
    tauri::async_runtime::spawn_blocking(|| tallyho_core::providers::repo_stars(REPO)).await.ok().flatten()
}

#[tauri::command]
fn snapshot(st: State<App>) -> Res<Snapshot> {
    st.eng.lock().map_err(e)?.snapshot().map_err(e)
}

#[tauri::command]
fn get_config(st: State<App>) -> Res<Config> {
    Ok(st.eng.lock().map_err(e)?.cfg.clone())
}

#[tauri::command]
fn save_config(app: AppHandle, st: State<App>, cfg: Config) -> Res<()> {
    cfg.save().map_err(e)?;
    let eng = st.eng.clone();
    std::thread::spawn(move || {
        if let Ok(mut g) = eng.lock() {
            g.reload_config();
            let _ = g.reprice();
        }
        cycle(&app, &eng, true);
    });
    Ok(())
}

#[tauri::command]
fn refresh(app: AppHandle, st: State<App>) -> Res<()> {
    let eng = st.eng.clone();
    std::thread::spawn(move || cycle(&app, &eng, true));
    Ok(())
}

fn cycle(app: &AppHandle, eng: &Arc<Mutex<Engine>>, limits: bool) {
    let snap = match eng.lock() {
        Ok(mut g) => g.tick(limits),
        Err(_) => return,
    };
    match snap {
        Ok((s, notes)) => {
            update_tray(app, &s);
            for n in notes {
                use tauri_plugin_notification::NotificationExt;
                let _ = app.notification().builder().title(&n.title).body(&n.body).show();
            }
            let _ = app.emit("updated", ());
        }
        Err(err) => eprintln!("tick failed: {err}"),
    }
}

fn update_tray(app: &AppHandle, s: &Snapshot) {
    let Some(tray) = app.tray_by_id("main") else { return };
    #[cfg(target_os = "macos")]
    let _ = tray.set_title(Some(&s.menubar_text));
    let _ = tray.set_tooltip(Some(&format!("Tallyho\n{}", s.menubar_text)));
    if let Ok(menu) = build_menu(app, Some(s)) {
        let _ = tray.set_menu(Some(menu));
    }
}

fn build_menu(app: &AppHandle, s: Option<&Snapshot>) -> tauri::Result<Menu<tauri::Wry>> {
    let menu = Menu::new(app)?;
    let info = |text: String| MenuItem::new(app, text, false, None::<&str>);
    if let Some(s) = s {
        menu.append(&info(format!(
            "Today {} · ${:.2}   Week {}   Month {}",
            human_tokens(s.today.tokens),
            s.today.cost,
            human_tokens(s.week.tokens),
            human_tokens(s.month.tokens)
        ))?)?;
        menu.append(&PredefinedMenuItem::separator(app)?)?;
        for l in s.limits.iter().filter(|l| l.visible) {
            let reset = l.resets_in.as_ref().map(|r| format!(" · resets in {r}")).unwrap_or_default();
            menu.append(&info(format!(
                "{} {} {}: {:.0}%{reset}",
                l.provider, l.account, l.label, l.used_percent
            ))?)?;
        }
        for r in s.renewals.iter().take(3) {
            menu.append(&info(format!("{} renews {} ({}d)", r.name, r.date, r.days))?)?;
        }
        menu.append(&PredefinedMenuItem::separator(app)?)?;
    }
    menu.append(&MenuItem::with_id(app, "open", "Open dashboard", true, None::<&str>)?)?;
    menu.append(&MenuItem::with_id(app, "refresh", "Refresh now", true, None::<&str>)?)?;
    menu.append(&MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?)?;
    Ok(menu)
}

fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

fn main() {
    let engine = Engine::open().expect("failed to open database");
    let eng = Arc::new(Mutex::new(engine));
    let start_hidden = std::env::args().any(|a| a == "--hidden");

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| show_main(app)))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--hidden"]),
        ))
        .manage(App { eng: eng.clone() })
        .invoke_handler(tauri::generate_handler![repo_stars, dashboard, sessions, session_calls, providers, detect_accounts, rename_account, app_info, check_update, snapshot, get_config, save_config, refresh])
        .setup(move |app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let handle = app.handle().clone();
            TrayIconBuilder::with_id("main")
                .icon(app.default_window_icon().cloned().expect("icon"))
                .tooltip("Tallyho")
                .menu(&build_menu(&handle, None)?)
                .show_menu_on_left_click(cfg!(target_os = "macos"))
                .on_menu_event(|app, ev| match ev.id().as_ref() {
                    "open" => show_main(app),
                    "refresh" => {
                        let eng = app.state::<App>().eng.clone();
                        let app = app.clone();
                        std::thread::spawn(move || cycle(&app, &eng, true));
                    }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, ev| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = ev {
                        show_main(tray.app_handle());
                    }
                })
                .build(app)?;

            if !start_hidden {
                show_main(&handle);
            }

            // Background loop: scan every minute, limits every 5 minutes.
            let eng = eng.clone();
            std::thread::spawn(move || {
                let mut n: u64 = 0;
                loop {
                    cycle(&handle, &eng, n % 5 == 0);
                    n += 1;
                    std::thread::sleep(Duration::from_secs(60));
                }
            });
            Ok(())
        })
        .on_window_event(|w, ev| {
            // Closing the window keeps the app in the tray.
            if let WindowEvent::CloseRequested { api, .. } = ev {
                api.prevent_close();
                let _ = w.hide();
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running Tallyho");
}
