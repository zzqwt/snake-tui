//! High-score persistence. All I/O errors are non-fatal.

use std::fs;
use std::path::PathBuf;

use directories::ProjectDirs;

fn score_path() -> Option<PathBuf> {
    ProjectDirs::from("dev", "snake-tui", "snake-tui").map(|dirs| dirs.data_dir().join("highscore"))
}

/// Load the saved high score, defaulting to zero.
pub fn load() -> u32 {
    score_path()
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|text| text.trim().parse().ok())
        .unwrap_or(0)
}

/// Save the high score, ignoring any failure.
pub fn save(score: u32) {
    let Some(path) = score_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(path, score.to_string());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn score_path_is_available() {
        // The path depends on the environment, but should resolve on any
        // normal desktop OS.
        assert!(score_path().is_some());
    }
}
