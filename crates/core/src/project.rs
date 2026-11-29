//! Maps a working directory to a project name, preferring the GitHub
//! `owner/repo` from the git remote so the same repo groups together across
//! machines and checkout paths.

use rusqlite::{Connection, OptionalExtension};
use std::path::{Path, PathBuf};

pub fn resolve(conn: &Connection, cwd: &str) -> String {
    if let Ok(Some(p)) = conn
        .query_row("SELECT project FROM projects WHERE cwd=?1", [cwd], |r| r.get::<_, String>(0))
        .optional()
    {
        return p;
    }
    let p = compute(cwd);
    // Only cache when the folder exists, so a later run on the right machine can do better.
    if Path::new(cwd).exists() {
        let _ = conn.execute(
            "INSERT OR REPLACE INTO projects(cwd,project) VALUES(?1,?2)",
            [cwd, &p],
        );
    }
    p
}

pub fn compute(cwd: &str) -> String {
    let path = PathBuf::from(cwd);
    if let Some(root) = git_root(&path) {
        if let Some(cfg) = git_config_path(&root) {
            if let Some(url) = origin_url(&cfg) {
                if let Some(slug) = normalize_remote(&url) {
                    return slug;
                }
            }
        }
        return leaf(&root);
    }
    leaf(&path)
}

fn leaf(p: &Path) -> String {
    p.file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| p.to_string_lossy().to_string())
}

fn git_root(start: &Path) -> Option<PathBuf> {
    let mut cur = Some(start);
    while let Some(d) = cur {
        if d.join(".git").exists() {
            return Some(d.to_path_buf());
        }
        cur = d.parent();
    }
    None
}

/// Handles normal repos and worktrees/submodules (where `.git` is a file).
fn git_config_path(root: &Path) -> Option<PathBuf> {
    let dotgit = root.join(".git");
    if dotgit.is_dir() {
        return Some(dotgit.join("config"));
    }
    let text = std::fs::read_to_string(&dotgit).ok()?;
    let gitdir = text.trim().strip_prefix("gitdir:")?.trim();
    let mut gd = PathBuf::from(gitdir);
    if gd.is_relative() {
        gd = root.join(gd);
    }
    if let Ok(common) = std::fs::read_to_string(gd.join("commondir")) {
        let mut c = PathBuf::from(common.trim());
        if c.is_relative() {
            c = gd.join(c);
        }
        return Some(c.join("config"));
    }
    Some(gd.join("config"))
}

fn origin_url(config: &Path) -> Option<String> {
    let text = std::fs::read_to_string(config).ok()?;
    let mut in_origin = false;
    let mut first_any: Option<String> = None;
    let mut in_remote = false;
    for line in text.lines() {
        let l = line.trim();
        if l.starts_with('[') {
            in_origin = l == "[remote \"origin\"]";
            in_remote = l.starts_with("[remote ");
            continue;
        }
        if let Some(v) = l.strip_prefix("url").map(str::trim_start).and_then(|r| r.strip_prefix('=')) {
            let v = v.trim().to_string();
            if in_origin {
                return Some(v);
            }
            if in_remote && first_any.is_none() {
                first_any = Some(v);
            }
        }
    }
    first_any
}

/// `git@github.com:owner/repo.git`, `https://github.com/owner/repo` -> `owner/repo`.
pub fn normalize_remote(url: &str) -> Option<String> {
    let u = url.trim().trim_end_matches('/').trim_end_matches(".git");
    let after_host = if let Some(i) = u.find("://") {
        let rest = &u[i + 3..];
        rest.split_once('/').map(|(_, p)| p)?
    } else if let Some((_, p)) = u.split_once(':') {
        p
    } else {
        return None;
    };
    let parts: Vec<&str> = after_host.split('/').filter(|s| !s.is_empty()).collect();
    if parts.len() >= 2 {
        Some(format!("{}/{}", parts[parts.len() - 2], parts[parts.len() - 1]))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn remotes() {
        assert_eq!(normalize_remote("git@github.com:octo/example-app.git").as_deref(), Some("octo/example-app"));
        assert_eq!(normalize_remote("https://github.com/a/b").as_deref(), Some("a/b"));
        assert_eq!(normalize_remote("https://user@github.com/a/b.git/").as_deref(), Some("a/b"));
    }
}
