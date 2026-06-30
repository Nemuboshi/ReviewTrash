use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageMatchResult {
    pub path: Option<String>,
    pub expected_names: Vec<String>,
}

#[must_use]
pub fn expected_names(line_number: usize) -> Vec<String> {
    vec![
        format!("{line_number}.png"),
        format!("{line_number:04}.png"),
    ]
}

#[must_use]
pub fn pick_candidate(candidates: &[PathBuf], line_number: usize) -> Option<PathBuf> {
    let target_plain = format!("{line_number}.png");
    let target_padded = format!("{line_number:04}.png");

    let mut ranked = candidates.to_vec();
    ranked.sort_by_key(|path| {
        let name = path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        let stem_len = path
            .file_stem()
            .and_then(|value| value.to_str())
            .map_or(usize::MAX, str::len);
        let rank = if name == target_plain {
            0
        } else if name == target_padded {
            1
        } else {
            2
        };
        (rank, stem_len, name)
    });
    ranked.into_iter().next()
}

#[must_use]
pub fn path_to_string(path: &Path) -> String {
    path.to_string_lossy().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_name_wins_over_padded_name() {
        let candidates = vec![PathBuf::from("0007.png"), PathBuf::from("7.png")];

        assert_eq!(Some(PathBuf::from("7.png")), pick_candidate(&candidates, 7));
    }
}
