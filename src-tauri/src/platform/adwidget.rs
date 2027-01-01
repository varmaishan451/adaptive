//! `.adwidget` ZIP package validator, safe extractor, and sandboxed asset reader.

use std::fs::{self, File};
use std::io::Read;
use std::path::{Component, Path, PathBuf};

use zip::ZipArchive;

use crate::models::AdwidgetManifest;

const MAX_PACKAGE_FILES: usize = 200;
const MAX_EXTRACTED_BYTES: u64 = 20 * 1024 * 1024; // 20 MB

pub struct ExtractedAdwidget {
    pub manifest: AdwidgetManifest,
    pub extract_dir: PathBuf,
    pub permissions_json: String,
}

fn is_valid_manifest_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 80
        && !id.starts_with('.')
        && !id.starts_with("adaptive.builtin.")
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_')
}

fn is_safe_relative_path(rel: &str) -> bool {
    if rel.is_empty() {
        return false;
    }
    let p = Path::new(rel);
    if p.is_absolute() {
        return false;
    }
    p.components()
        .all(|c| matches!(c, Component::Normal(_)))
}

/// Validates and extracts a `.adwidget` / `.zip` package into `<app_data_dir>/widgets/<id>/`.
pub fn install_adwidget(
    app_data_dir: &Path,
    package_path: &Path,
) -> Result<ExtractedAdwidget, String> {
    if !package_path.is_file() {
        return Err("Selected package file does not exist.".to_string());
    }

    let file = File::open(package_path).map_err(|e| format!("Failed to open package: {e}"))?;
    let mut archive =
        ZipArchive::new(file).map_err(|e| format!("Invalid .adwidget ZIP archive: {e}"))?;

    if archive.len() > MAX_PACKAGE_FILES {
        return Err(format!(
            "Package contains too many files (max {MAX_PACKAGE_FILES})."
        ));
    }

    // 1. Locate and validate root manifest.json
    let manifest: AdwidgetManifest = {
        let mut manifest_entry = archive
            .by_name("manifest.json")
            .map_err(|_| "Missing root manifest.json inside .adwidget package.".to_string())?;
        if manifest_entry.size() > 256 * 1024 {
            return Err("manifest.json exceeds 256 KB limit.".to_string());
        }
        let mut raw = String::new();
        manifest_entry
            .read_to_string(&mut raw)
            .map_err(|e| format!("manifest.json is not valid UTF-8: {e}"))?;
        serde_json::from_str(&raw).map_err(|e| format!("Invalid manifest.json: {e}"))?
    };

    let manifest_id = manifest.id.trim();
    if !is_valid_manifest_id(manifest_id) {
        return Err(
            "Invalid manifest.id (use only letters, digits, '.', '-', '_'; cannot use 'adaptive.builtin.*')."
                .to_string(),
        );
    }

    let entry_rel = manifest.entry.trim().trim_start_matches("./");
    if !is_safe_relative_path(entry_rel) {
        return Err("Invalid manifest.entry path.".to_string());
    }
    if archive.by_name(entry_rel).is_err() {
        return Err(format!(
            "Entry file '{entry_rel}' declared in manifest.json was not found in archive."
        ));
    }

    // 2. Validate every archive entry for zip-slip and total size before extracting
    let mut total_bytes: u64 = 0;
    for i in 0..archive.len() {
        let entry = archive
            .by_index(i)
            .map_err(|e| format!("Failed reading archive entry: {e}"))?;
        if entry.enclosed_name().is_none() {
            return Err(format!(
                "Unsafe path detected in archive: '{}'",
                entry.name()
            ));
        }
        total_bytes = total_bytes.saturating_add(entry.size());
        if total_bytes > MAX_EXTRACTED_BYTES {
            return Err("Package exceeds 20 MB uncompressed size limit.".to_string());
        }
    }

    // 3. Extract cleanly into %APPDATA%/com.adaptive.desktop/widgets/<manifest_id>/
    let widgets_root = app_data_dir.join("widgets");
    let extract_dir = widgets_root.join(manifest_id);
    if extract_dir.exists() {
        fs::remove_dir_all(&extract_dir)
            .map_err(|e| format!("Failed to clean previous widget version: {e}"))?;
    }
    fs::create_dir_all(&extract_dir)
        .map_err(|e| format!("Failed to create widget directory: {e}"))?;

    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| format!("Failed reading archive entry: {e}"))?;
        let Some(rel_path) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
            return Err("Unsafe path in archive.".to_string());
        };
        let out_path = extract_dir.join(rel_path);

        if entry.is_dir() {
            fs::create_dir_all(&out_path)
                .map_err(|e| format!("Failed to create directory: {e}"))?;
        } else {
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("Failed to create parent directory: {e}"))?;
            }
            let mut out_file =
                File::create(&out_path).map_err(|e| format!("Failed to write file: {e}"))?;
            std::io::copy(&mut entry, &mut out_file)
                .map_err(|e| format!("Failed to extract file: {e}"))?;
        }
    }

    let permissions_json = serde_json::to_string(manifest.permissions.as_deref().unwrap_or(&[]))
        .unwrap_or_else(|_| "[]".to_string());

    Ok(ExtractedAdwidget {
        manifest,
        extract_dir,
        permissions_json,
    })
}

/// Reads a UTF-8 asset file strictly inside `package_dir` (preventing path traversal).
pub fn read_adwidget_asset(package_dir: &Path, relative_path: &str) -> Result<String, String> {
    let trimmed = relative_path.trim().trim_start_matches("./");
    if !is_safe_relative_path(trimmed) {
        return Err("Invalid relative asset path.".to_string());
    }

    let canonical_base = package_dir
        .canonicalize()
        .map_err(|e| format!("Widget package directory not found: {e}"))?;
    let target = canonical_base.join(trimmed);
    let canonical_target = target
        .canonicalize()
        .map_err(|e| format!("Widget asset '{trimmed}' not found: {e}"))?;

    if !canonical_target.starts_with(&canonical_base) {
        return Err("Access denied: path escapes widget package directory.".to_string());
    }

    fs::read_to_string(&canonical_target)
        .map_err(|e| format!("Failed to read widget asset '{trimmed}': {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    fn make_zip(name: &str, entries: &[(&str, &str)]) -> PathBuf {
        let dir = std::env::temp_dir().join("adaptive-qa");
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join(name);
        let file = File::create(&path).unwrap();
        let mut writer = ZipWriter::new(file);
        for (entry_name, content) in entries {
            writer
                .start_file(*entry_name, SimpleFileOptions::default())
                .unwrap();
            writer.write_all(content.as_bytes()).unwrap();
        }
        writer.finish().unwrap();
        path
    }

    #[test]
    fn test_valid_adwidget_install_and_asset_read() {
        let app_data = std::env::temp_dir().join("adaptive-qa").join("appdata-valid");
        let _ = fs::remove_dir_all(&app_data);
        let pkg = make_zip(
            "valid.adwidget",
            &[
                (
                    "manifest.json",
                    r#"{"id":"com.qa.hello","name":"Hello QA","version":"1.0.0","entry":"index.html","permissions":["context.read"]}"#,
                ),
                ("index.html", "<h1>Hello QA</h1>"),
            ],
        );

        let extracted = install_adwidget(&app_data, &pkg).unwrap();
        assert_eq!(extracted.manifest.id, "com.qa.hello");
        let html = read_adwidget_asset(&extracted.extract_dir, "index.html").unwrap();
        assert_eq!(html, "<h1>Hello QA</h1>");

        // Traversal in read_adwidget_asset must be rejected
        assert!(read_adwidget_asset(&extracted.extract_dir, "../adaptive.db").is_err());

        let _ = fs::remove_dir_all(&app_data);
        let _ = fs::remove_file(&pkg);
    }

    #[test]
    fn test_rejects_zip_slip_missing_manifest_and_reserved_id() {
        let app_data = std::env::temp_dir().join("adaptive-qa").join("appdata-bad");
        let _ = fs::remove_dir_all(&app_data);

        let zip_slip = make_zip(
            "zipslip.adwidget",
            &[
                (
                    "manifest.json",
                    r#"{"id":"com.qa.slip","name":"Slip","version":"1.0.0","entry":"index.html"}"#,
                ),
                ("index.html", "ok"),
                ("../../evil.txt", "pwn"),
            ],
        );
        assert!(install_adwidget(&app_data, &zip_slip).is_err());

        let no_manifest = make_zip("nomanifest.adwidget", &[("index.html", "hi")]);
        assert!(install_adwidget(&app_data, &no_manifest).is_err());

        let reserved_id = make_zip(
            "reserved.adwidget",
            &[
                (
                    "manifest.json",
                    r#"{"id":"adaptive.builtin.fake","name":"Fake","version":"1.0.0","entry":"index.html"}"#,
                ),
                ("index.html", "hi"),
            ],
        );
        assert!(install_adwidget(&app_data, &reserved_id).is_err());

        let _ = fs::remove_dir_all(&app_data);
        let _ = fs::remove_file(&zip_slip);
        let _ = fs::remove_file(&no_manifest);
        let _ = fs::remove_file(&reserved_id);
    }
}
