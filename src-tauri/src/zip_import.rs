use crate::app_state;
use crate::tour_detection::{self, SourceType, TourInfo};
use std::fs::{self, File};
use std::io;
use std::path::{Component, Path, PathBuf};
use zip::ZipArchive;

pub fn import_zip(path: &Path) -> Result<TourInfo, String> {
    if !path.is_file() {
        return Err("ZIP file cannot be read.".to_string());
    }

    if path
        .extension()
        .map(|extension| extension.to_string_lossy().to_ascii_lowercase())
        != Some("zip".to_string())
    {
        return Err("Invalid ZIP file.".to_string());
    }

    let file = File::open(path).map_err(|err| format!("ZIP file cannot be read: {err}"))?;
    let mut archive =
        ZipArchive::new(file).map_err(|err| format!("Invalid ZIP file: {err}"))?;
    let extract_dir = next_extract_dir(path)?;
    fs::create_dir_all(&extract_dir)
        .map_err(|err| format!("ZIP extraction failed: {err}"))?;

    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .map_err(|err| format!("ZIP extraction failed: {err}"))?;
        let relative_path = safe_zip_path(entry.name())?;
        let out_path = extract_dir.join(relative_path);

        ensure_inside(&extract_dir, &out_path)?;

        if entry.is_dir() {
            fs::create_dir_all(&out_path)
                .map_err(|err| format!("ZIP extraction failed: {err}"))?;
        } else {
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent)
                    .map_err(|err| format!("ZIP extraction failed: {err}"))?;
            }
            let mut output = File::create(&out_path)
                .map_err(|err| format!("ZIP extraction failed: {err}"))?;
            io::copy(&mut entry, &mut output)
                .map_err(|err| format!("ZIP extraction failed: {err}"))?;
        }
    }

    tour_detection::detect_tour_root(&extract_dir, SourceType::Zip)
}

fn next_extract_dir(zip_path: &Path) -> Result<PathBuf, String> {
    let stem = zip_path
        .file_stem()
        .map(|stem| stem.to_string_lossy().to_string())
        .unwrap_or_else(|| "tour".to_string());
    let safe_name = sanitize_name(&stem);
    Ok(app_state::app_data_dir()?
        .join("tours")
        .join(format!("{safe_name}-{}", tour_detection::current_timestamp())))
}

fn sanitize_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                ch
            } else {
                '-'
            }
        })
        .collect();
    cleaned.trim_matches('-').to_string()
}

fn safe_zip_path(name: &str) -> Result<PathBuf, String> {
    let path = Path::new(name);
    if path.is_absolute() {
        return Err("ZIP entry uses an absolute path.".to_string());
    }

    let mut safe = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => safe.push(part),
            Component::CurDir => {}
            _ => return Err("ZIP entry contains an unsafe path.".to_string()),
        }
    }

    if safe.as_os_str().is_empty() {
        return Err("ZIP entry contains an unsafe path.".to_string());
    }

    Ok(safe)
}

fn ensure_inside(root: &Path, child: &Path) -> Result<(), String> {
    let normalized_root = root
        .canonicalize()
        .map_err(|err| format!("ZIP extraction failed: {err}"))?;
    let parent = child
        .parent()
        .ok_or_else(|| "ZIP entry contains an unsafe path.".to_string())?;
    let normalized_parent = parent
        .canonicalize()
        .or_else(|_| fs::create_dir_all(parent).and_then(|_| parent.canonicalize()))
        .map_err(|err| format!("ZIP extraction failed: {err}"))?;

    if !normalized_parent.starts_with(normalized_root) {
        return Err("ZIP entry would extract outside the tour folder.".to_string());
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zip_slip_paths() {
        assert!(safe_zip_path("../bad.txt").is_err());
        assert!(safe_zip_path("/bad.txt").is_err());
        assert!(safe_zip_path("ok/file.txt").is_ok());
    }
}
