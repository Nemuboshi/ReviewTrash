use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectData {
    pub ass_path: PathBuf,
    pub image_dir: PathBuf,
    pub reviewed_indexes: Vec<usize>,
}

#[derive(Debug, Error)]
pub enum ProjectFileError {
    #[error("failed to read or write project file: {0}")]
    Io(#[from] io::Error),
    #[error("failed to parse project file: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Serialize, Deserialize)]
struct ProjectPayload {
    ass_path: String,
    image_dir: String,
    reviewed_indexes: Vec<usize>,
}

#[must_use]
pub fn build_project_path(ass_path: impl AsRef<Path>, project_dir: impl AsRef<Path>) -> PathBuf {
    let stem = ass_path
        .as_ref()
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("subtitle");
    project_dir
        .as_ref()
        .join(format!("{stem}.subtitle-project.json"))
}

/// Writes project metadata to disk.
///
/// # Errors
///
/// Returns [`ProjectFileError`] when serialization or file writing fails.
pub fn write_project(
    project_path: impl AsRef<Path>,
    data: &ProjectData,
) -> Result<PathBuf, ProjectFileError> {
    let path = project_path.as_ref();
    let base = path.parent().unwrap_or_else(|| Path::new("."));
    let payload = ProjectPayload {
        ass_path: to_relative_or_absolute(base, &data.ass_path),
        image_dir: to_relative_or_absolute(base, &data.image_dir),
        reviewed_indexes: data.reviewed_indexes.clone(),
    };
    let content = serde_json::to_string_pretty(&payload)?;
    fs::write(path, content)?;
    Ok(path.to_path_buf())
}

/// Reads project metadata from disk if the project file exists.
///
/// # Errors
///
/// Returns [`ProjectFileError`] when the project file cannot be read or parsed.
pub fn read_project(
    project_path: impl AsRef<Path>,
) -> Result<Option<ProjectData>, ProjectFileError> {
    let path = project_path.as_ref();
    if !path.exists() {
        return Ok(None);
    }

    let payload: ProjectPayload = serde_json::from_str(&fs::read_to_string(path)?)?;
    let base = path.parent().unwrap_or_else(|| Path::new("."));
    Ok(Some(ProjectData {
        ass_path: to_absolute(base, &payload.ass_path),
        image_dir: to_absolute(base, &payload.image_dir),
        reviewed_indexes: payload.reviewed_indexes,
    }))
}

fn to_relative_or_absolute(base: &Path, value: &Path) -> String {
    let base = base.canonicalize().unwrap_or_else(|_| base.to_path_buf());
    let value = value.canonicalize().unwrap_or_else(|_| value.to_path_buf());
    value.strip_prefix(base).map_or_else(
        |_| value.to_string_lossy().to_string(),
        |path| path.to_string_lossy().to_string(),
    )
}

fn to_absolute(base: &Path, value: &str) -> PathBuf {
    let candidate = PathBuf::from(value);
    if candidate.is_absolute() {
        candidate
    } else {
        base.join(candidate)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_and_load_project_roundtrip() {
        let tmpdir = tempfile::tempdir().unwrap();
        let root = tmpdir.path();
        let ass_path = root.join("sub.ass");
        let image_dir = root.join("images");
        fs::write(&ass_path, "demo").unwrap();
        fs::create_dir(&image_dir).unwrap();

        let project_path = root.join("session.subtitle-project.json");
        let data = ProjectData {
            ass_path: ass_path.clone(),
            image_dir: image_dir.clone(),
            reviewed_indexes: vec![0, 1],
        };

        write_project(&project_path, &data).unwrap();
        let loaded = read_project(&project_path).unwrap().unwrap();

        assert_eq!(ass_path, loaded.ass_path);
        assert_eq!(image_dir, loaded.image_dir);
        assert_eq!(vec![0, 1], loaded.reviewed_indexes);
    }
}
