use std::path::PathBuf;

pub fn home() -> PathBuf {
    dirs::home_dir().unwrap_or_else(|| PathBuf::from("."))
}

/// Where the app keeps its database, pricing cache and snapshot.
pub fn data_dir() -> PathBuf {
    let base = dirs::data_local_dir().unwrap_or_else(home);
    let d = base.join("Tallyho");
    let _ = std::fs::create_dir_all(&d);
    d
}

pub fn config_path() -> PathBuf {
    data_dir().join("config.json")
}

pub fn db_path() -> PathBuf {
    data_dir().join("tracker.db")
}

pub fn snapshot_path() -> PathBuf {
    data_dir().join("snapshot.json")
}

/// macOS widget extensions are sandboxed and can only read their App Group
/// container, so the snapshot is mirrored there too.
/// Signed macOS builds set TALLYHO_APP_GROUP to "<TEAMID>.tallyho" at compile time.
pub const MACOS_APP_GROUP: &str = match option_env!("TALLYHO_APP_GROUP") {
    Some(g) => g,
    None => "group.app.tallyho",
};

pub fn extra_snapshot_paths() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if cfg!(target_os = "macos") {
        v.push(
            home()
                .join("Library/Group Containers")
                .join(MACOS_APP_GROUP)
                .join("snapshot.json"),
        );
    }
    v
}
