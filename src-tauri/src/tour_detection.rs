use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SourceType {
    Zip,
    Folder,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DetectedPlatform {
    Cloudpano,
    Generic,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TourInfo {
    pub name: String,
    pub root_path: String,
    pub index_path: String,
    pub source_type: SourceType,
    pub file_count: usize,
    pub detected_platform: Option<DetectedPlatform>,
    pub imported_at: Option<String>,
}

#[derive(Debug, Clone)]
struct Candidate {
    root: PathBuf,
    score: u32,
}

pub fn detect_tour_root(search_root: &Path, source_type: SourceType) -> Result<TourInfo, String> {
    if !search_root.exists() {
        return Err("Folder cannot be read.".to_string());
    }

    let mut candidates = Vec::new();

    for entry in WalkDir::new(search_root).follow_links(false) {
        let entry = entry.map_err(|err| format!("Folder cannot be read: {err}"))?;
        if !entry.file_type().is_file() {
            continue;
        }

        if entry
            .file_name()
            .to_string_lossy()
            .eq_ignore_ascii_case("index.html")
        {
            if let Some(parent) = entry.path().parent() {
                candidates.push(Candidate {
                    root: parent.to_path_buf(),
                    score: score_root(parent),
                });
            }
        }
    }

    if candidates.is_empty() {
        return Err("No index.html found.".to_string());
    }

    candidates.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| a.root.components().count().cmp(&b.root.components().count()))
            .then_with(|| a.root.cmp(&b.root))
    });

    let best = &candidates[0];
    let ties: Vec<_> = candidates
        .iter()
        .filter(|candidate| candidate.score == best.score)
        .collect();

    if ties.len() > 1 {
        let paths = ties
            .iter()
            .map(|candidate| candidate.root.display().to_string())
            .collect::<Vec<_>>()
            .join(", ");
        return Err(format!("Multiple equally likely tour roots found: {paths}"));
    }

    let root = fs::canonicalize(&best.root)
        .map_err(|err| format!("Folder cannot be read: {err}"))?;
    let index = root.join("index.html");
    let file_count = count_files(&root)?;
    let name = root
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| "Imported Tour".to_string());
    let detected_platform = if root.join("js").join("tourData.js").is_file() {
        Some(DetectedPlatform::Cloudpano)
    } else {
        Some(DetectedPlatform::Generic)
    };

    Ok(TourInfo {
        name,
        root_path: root.display().to_string(),
        index_path: index.display().to_string(),
        source_type,
        file_count,
        detected_platform,
        imported_at: Some(current_timestamp()),
    })
}

fn score_root(root: &Path) -> u32 {
    let mut score = 100;

    if root.join("js").join("tourData.js").is_file() {
        score += 50;
    }
    if root.join("js").is_dir() {
        score += 20;
    }
    if root.join("images").is_dir() {
        score += 20;
    }
    if root.join("public").is_dir() {
        score += 10;
    }
    if root.join("assets").is_dir() {
        score += 5;
    }

    score
}

fn count_files(root: &Path) -> Result<usize, String> {
    let mut count = 0;

    for entry in WalkDir::new(root).follow_links(false) {
        let entry = entry.map_err(|err| format!("Folder cannot be read: {err}"))?;
        if entry.file_type().is_file() {
            count += 1;
        }
    }

    Ok(count)
}

pub fn current_timestamp() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};

    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default();
    seconds.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{create_dir_all, write};

    #[test]
    fn detects_cloudpano_root() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("Tour");
        create_dir_all(root.join("js")).unwrap();
        create_dir_all(root.join("images")).unwrap();
        write(root.join("index.html"), "").unwrap();
        write(root.join("js").join("tourData.js"), "").unwrap();

        let info = detect_tour_root(temp.path(), SourceType::Folder).unwrap();

        assert_eq!(info.name, "Tour");
        assert!(matches!(
            info.detected_platform,
            Some(DetectedPlatform::Cloudpano)
        ));
    }

    #[test]
    fn rejects_missing_index() {
        let temp = tempfile::tempdir().unwrap();
        let error = detect_tour_root(temp.path(), SourceType::Folder).unwrap_err();

        assert_eq!(error, "No index.html found.");
    }
}
