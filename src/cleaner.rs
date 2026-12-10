use std::fs;
use std::io;
use std::path::PathBuf;

use crate::config::AppPaths;

/// Cleanup targets corresponding to the two action cards in `Program.cs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    NetControlPort,
    Windscribe2,
}

impl Target {
    /// Display name matching `buttonName` in `Program.cs`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::NetControlPort => "NetControlPort",
            Self::Windscribe2 => "Windscribe2",
        }
    }

    /// Parses a CLI target argument.
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "net-control-port" | "netcontrolport" | "ncp" => Some(Self::NetControlPort),
            "windscribe2" | "ws2" => Some(Self::Windscribe2),
            _ => None,
        }
    }
}

/// Outcome of cleaning a target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CleanOutcome {
    NotFound,
    Deleted(Vec<PathBuf>),
}

/// Returns candidate Linux filesystem paths for the given Windscribe target.
pub fn target_paths(paths: &AppPaths, target: Target) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(cfg) = &paths.windscribe_config_dir {
        match target {
            Target::NetControlPort => {
                out.push(cfg.join("NetControlPort"));
                out.push(cfg.join("NetControlPort.conf"));
            }
            Target::Windscribe2 => {
                out.push(cfg.join("Windscribe2.conf"));
                out.push(cfg.join("Windscribe2"));
            }
        }
    }
    if target == Target::Windscribe2
        && let Some(data) = &paths.windscribe_data_dir
    {
        out.push(data.join("Windscribe2"));
    }
    out
}

/// Returns existing paths for `target` (including broken symlinks via `symlink_metadata`).
pub fn existing_paths(paths: &AppPaths, target: Target) -> Vec<PathBuf> {
    target_paths(paths, target)
        .into_iter()
        .filter(|p| fs::symlink_metadata(p).is_ok())
        .collect()
}

/// Removes all existing files, symlinks, or directories for `target`.
pub fn clean_target(paths: &AppPaths, target: Target) -> io::Result<CleanOutcome> {
    let existing = existing_paths(paths, target);
    if existing.is_empty() {
        return Ok(CleanOutcome::NotFound);
    }

    let mut deleted = Vec::with_capacity(existing.len());
    for path in existing {
        // Inspect the entry itself so a symlink to an external directory is unlinked, not traversed.
        let meta = fs::symlink_metadata(&path)?;
        if meta.file_type().is_dir() {
            fs::remove_dir_all(&path)?;
        } else {
            fs::remove_file(&path)?;
        }
        deleted.push(path);
    }
    Ok(CleanOutcome::Deleted(deleted))
}
