use crate::config::AppPaths;
use crate::network::{download_checked, get_json};
use serde_json::Value;
use std::fs::{self, File};
use std::path::{Component, Path, PathBuf};
use std::time::Duration;
use zip::ZipArchive;

pub fn java_path(paths: &AppPaths, major: u32) -> Option<PathBuf> {
    if !paths.java.exists() {
        return None;
    }
    walk_files(&paths.java.join(major.to_string()), &mut |path| {
        path.file_name()
            .is_some_and(|name| name == if cfg!(windows) { "java.exe" } else { "java" })
            && path
                .parent()
                .and_then(Path::file_name)
                .is_some_and(|name| name == "bin")
    })
    .into_iter()
    .next()
}

pub fn download_java(paths: &AppPaths, major: u32) -> Result<PathBuf, String> {
    if let Some(path) = java_path(paths, major) {
        return Ok(path);
    }
    let architecture = if cfg!(target_arch = "aarch64") {
        "aarch64"
    } else {
        "x64"
    };
    let os = if cfg!(target_os = "windows") {
        "windows"
    } else {
        "linux"
    };
    let url = format!(
        "https://api.adoptium.net/v3/assets/latest/{major}/hotspot?architecture={architecture}&image_type=jre&os={os}&vendor=eclipse"
    );
    let releases = get_json(&url)?;
    let package = releases
        .as_array()
        .and_then(|values| values.first())
        .and_then(|value| value.get("binary"))
        .and_then(|value| value.get("package"))
        .ok_or_else(|| "No matching Eclipse Temurin Java runtime was found.".to_owned())?;
    let download_url = package
        .get("link")
        .and_then(Value::as_str)
        .ok_or_else(|| "Eclipse Temurin package has no download URL.".to_owned())?;
    let checksum = package
        .get("checksum")
        .and_then(Value::as_str)
        .ok_or_else(|| "Eclipse Temurin package has no SHA-256 checksum.".to_owned())?;
    if checksum.len() != 64 || !checksum.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Eclipse Temurin package has an invalid SHA-256 checksum.".into());
    }
    let archive = paths.java.join(format!("download_{major}.pkg"));
    download_checked(download_url, &archive, "sha256", checksum)?;
    let target = paths.java.join(major.to_string());
    if target.exists() {
        fs::remove_dir_all(&target).map_err(|e| format!("Removing old Java runtime: {e}"))?;
    }
    fs::create_dir_all(&target).map_err(|e| format!("Creating Java directory: {e}"))?;
    let result = extract_runtime(&archive, &target);
    let _ = fs::remove_file(&archive);
    result?;
    java_path(paths, major).ok_or_else(|| "Java executable was not found after extraction.".into())
}

fn extract_runtime(archive: &Path, target: &Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        extract_zip(archive, target)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let file = File::open(archive).map_err(|e| format!("Opening Java archive: {e}"))?;
        let decoder = flate2::read::GzDecoder::new(file);
        tar::Archive::new(decoder)
            .unpack(target)
            .map_err(|e| format!("Extracting Java archive: {e}"))
    }
}

pub fn extract_zip(archive: &Path, target: &Path) -> Result<(), String> {
    let file = File::open(archive).map_err(|e| format!("Opening {}: {e}", archive.display()))?;
    let mut zip = ZipArchive::new(file).map_err(|e| format!("Reading ZIP archive: {e}"))?;
    for index in 0..zip.len() {
        let mut item = zip
            .by_index(index)
            .map_err(|e| format!("Reading ZIP entry: {e}"))?;
        let Some(relative) = item.enclosed_name() else {
            continue;
        };
        if relative.components().any(|part| {
            matches!(
                part,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        }) {
            continue;
        }
        let output = target.join(relative);
        if item.is_dir() {
            fs::create_dir_all(&output)
                .map_err(|e| format!("Creating {}: {e}", output.display()))?;
            continue;
        }
        if let Some(parent) = output.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Creating {}: {e}", parent.display()))?;
        }
        let mut file =
            File::create(&output).map_err(|e| format!("Creating {}: {e}", output.display()))?;
        std::io::copy(&mut item, &mut file)
            .map_err(|e| format!("Extracting {}: {e}", output.display()))?;
    }
    Ok(())
}

fn walk_files(directory: &Path, predicate: &mut impl FnMut(&Path) -> bool) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(directory) else {
        return Vec::new();
    };
    let mut result = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            result.extend(walk_files(&path, predicate));
        } else if predicate(&path) {
            result.push(path);
        }
    }
    result
}

pub fn delete_managed_java(paths: &AppPaths) -> Result<(), String> {
    let metadata =
        fs::symlink_metadata(&paths.java).map_err(|e| format!("Inspecting Java directory: {e}"))?;
    if metadata.file_type().is_symlink() {
        return Err("The managed Java directory must not be a symbolic link.".into());
    }
    fs::remove_dir_all(&paths.java).map_err(|e| format!("Deleting Java runtimes: {e}"))?;
    fs::create_dir_all(&paths.java).map_err(|e| format!("Recreating Java directory: {e}"))
}

pub fn latest_pumpkin() -> Result<Value, String> {
    crate::network::github_api_json(
        "https://api.github.com/repos/Pumpkin-MC/Pumpkin/releases/latest",
    )
}

pub fn pumpkin_asset(release: &Value) -> Result<(String, String, String), String> {
    let arch = if cfg!(target_arch = "aarch64") {
        "ARM64"
    } else {
        "X64"
    };
    let os = if cfg!(target_os = "windows") {
        "Windows"
    } else {
        "Linux"
    };
    let extension = if cfg!(target_os = "windows") {
        ".exe"
    } else {
        ""
    };
    let expected = format!("pumpkin-{arch}-{os}{extension}");
    let asset = release
        .get("assets")
        .and_then(Value::as_array)
        .and_then(|assets| {
            assets.iter().find(|asset| {
                asset
                    .get("name")
                    .and_then(Value::as_str)
                    .is_some_and(|name| name.eq_ignore_ascii_case(&expected))
            })
        })
        .ok_or_else(|| format!("PumpkinMC binary not found for {os} {arch}."))?;
    let digest = asset
        .get("digest")
        .and_then(Value::as_str)
        .and_then(|value| value.strip_prefix("sha256:"))
        .ok_or_else(|| "PumpkinMC release SHA-256 checksum is missing.".to_owned())?;
    let url = crate::network::github_asset_download_url(
        asset
            .get("id")
            .ok_or_else(|| "PumpkinMC asset has no ID.".to_owned())?,
    )?;
    let version = release
        .get("tag_name")
        .or_else(|| release.get("name"))
        .and_then(Value::as_str)
        .unwrap_or("latest")
        .to_owned();
    Ok((url, digest.to_owned(), version))
}

pub fn _client_timeout() -> Duration {
    Duration::from_secs(60)
}
