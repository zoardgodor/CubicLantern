use crate::config::AppPaths;
use crate::downloads::{download_java, extract_zip, latest_pumpkin, pumpkin_asset};
use crate::metadata::{ServerMeta, ServerType};
use crate::network::{download, download_checked, get_json};
use crate::properties;
use crate::versions::{forge_version, java_major, mojang_version, neoforge_version};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Clone, Debug)]
pub struct CreateRequest {
    pub name: String,
    pub kind: ServerType,
    pub version: String,
    pub ram_mb: u64,
    pub properties: BTreeMap<String, String>,
    pub transfer_from: Option<PathBuf>,
    pub transfer_base_name: Option<String>,
}

pub fn create_server(
    paths: &AppPaths,
    request: &CreateRequest,
    progress: impl Fn(&str, i32),
) -> Result<PathBuf, String> {
    let directory_name = sanitize_server_name(&request.name)?;
    let destination = paths.servers.join(directory_name);
    if destination.exists() {
        return Err("A server with this name already exists.".into());
    }
    fs::create_dir(&destination).map_err(|e| format!("Creating server directory: {e}"))?;
    let result = create_into(paths, request, &destination, &progress);
    if result.is_err() {
        let _ = fs::remove_dir_all(&destination);
    }
    result.map(|()| destination)
}

pub fn sanitize_server_name(name: &str) -> Result<String, String> {
    let sanitized = name
        .trim()
        .chars()
        .map(|ch| if "\\/:*?\"<>|".contains(ch) { '_' } else { ch })
        .collect::<String>()
        .trim_matches([' ', '.'])
        .to_owned();
    if name.trim().is_empty() || sanitized.is_empty() {
        return Err("Please enter a server name.".into());
    }
    Ok(sanitized)
}

fn create_into(
    paths: &AppPaths,
    request: &CreateRequest,
    destination: &Path,
    progress: &impl Fn(&str, i32),
) -> Result<(), String> {
    let mut meta = ServerMeta::new(
        &request.name,
        request.kind,
        &request.version,
        request.ram_mb,
    );
    meta.path = destination.to_path_buf();
    if request.kind.java() {
        let mut major = java_major(&request.version);
        if major == 16 {
            major = 17;
        }
        meta.set("java", Value::from(major));
        progress(&format!("Downloading Java {major}..."), 0);
        download_java(paths, major)?;
    }

    progress("Downloading server files...", 0);
    match request.kind {
        ServerType::Vanilla => create_vanilla(&request.version, destination, &mut meta)?,
        ServerType::Paper => create_paper(&request.version, destination, &mut meta)?,
        ServerType::Purpur => create_purpur(&request.version, destination, &mut meta)?,
        ServerType::Fabric => create_fabric(&request.version, destination, &mut meta)?,
        ServerType::Forge | ServerType::Neoforge => create_forge(
            paths,
            request.kind,
            &request.version,
            destination,
            &mut meta,
            progress,
        )?,
        ServerType::Bedrock => create_bedrock(&request.version, destination, &mut meta)?,
        ServerType::Pumpkin => create_pumpkin(destination, &mut meta)?,
    }

    progress("Writing configuration...", -1);
    if request.kind.java() {
        fs::write(destination.join("eula.txt"), "eula=true\n")
            .map_err(|e| format!("Writing EULA file: {e}"))?;
        properties::write(
            &destination.join("server.properties"),
            &request.properties,
            true,
        )?;
    } else if request.kind == ServerType::Bedrock {
        properties::write(
            &destination.join("server.properties"),
            &request.properties,
            false,
        )?;
    }
    meta.save()?;
    if let Some(source) = &request.transfer_from {
        crate::backup::transfer_server(
            source,
            destination,
            &mut meta,
            request
                .transfer_base_name
                .as_deref()
                .unwrap_or(&request.name),
        )?;
    }
    progress("Ready", 100);
    Ok(())
}

fn create_vanilla(version: &str, directory: &Path, meta: &mut ServerMeta) -> Result<(), String> {
    let server = mojang_version(version)?
        .pointer("/downloads/server")
        .cloned()
        .ok_or_else(|| "Mojang did not provide a server JAR for this version.".to_owned())?;
    let url = server
        .get("url")
        .and_then(Value::as_str)
        .ok_or_else(|| "Mojang server metadata has no download URL.".to_owned())?;
    let sha1 = server
        .get("sha1")
        .and_then(Value::as_str)
        .ok_or_else(|| "Mojang server metadata has no SHA-1 checksum.".to_owned())?;
    download_checked(url, &directory.join("server.jar"), "sha1", sha1)?;
    meta.set("fajl", Value::String("server.jar".into()));
    Ok(())
}

fn create_paper(version: &str, directory: &Path, meta: &mut ServerMeta) -> Result<(), String> {
    let (build, url, sha) = paper_latest(version)?;
    download_checked(&url, &directory.join("server.jar"), "sha256", &sha)?;
    meta.set("jar_build", Value::from(build));
    meta.set("jar_sha256", Value::String(sha));
    meta.set("fajl", Value::String("server.jar".into()));
    Ok(())
}

fn paper_latest(version: &str) -> Result<(u64, String, String), String> {
    let v3 = format!("https://fill.papermc.io/v3/projects/paper/versions/{version}/builds/latest");
    if let Ok(response) = get_json(&v3)
        && let (Some(build), Some(download)) = (
            response
                .get("build")
                .or_else(|| response.get("id"))
                .and_then(Value::as_u64),
            response.pointer("/downloads/server:default"),
        )
        && let (Some(url), Some(checksum)) = (
            download.get("url").and_then(Value::as_str),
            download
                .pointer("/checksums/sha256")
                .and_then(Value::as_str),
        )
    {
        return Ok((build, url.to_owned(), checksum.to_owned()));
    }
    let response = get_json(&format!(
        "https://api.papermc.io/v2/projects/paper/versions/{version}/builds"
    ))?;
    let build = response
        .pointer("/builds")
        .and_then(Value::as_array)
        .and_then(|builds| builds.last())
        .ok_or_else(|| "Paper returned no builds for this Minecraft version.".to_owned())?;
    let build_number = build
        .get("build")
        .and_then(Value::as_u64)
        .ok_or_else(|| "Paper build metadata has no build number.".to_owned())?;
    let name = build
        .pointer("/downloads/application/name")
        .and_then(Value::as_str)
        .ok_or_else(|| "Paper build metadata has no JAR filename.".to_owned())?;
    let url = format!(
        "https://api.papermc.io/v2/projects/paper/versions/{version}/builds/{build_number}/downloads/{name}"
    );
    Ok((build_number, url, String::new()))
}

fn create_purpur(version: &str, directory: &Path, meta: &mut ServerMeta) -> Result<(), String> {
    let response = get_json(&format!(
        "https://api.purpurmc.org/v2/purpur/{version}/latest"
    ))?;
    let build = response
        .get("build")
        .and_then(Value::as_u64)
        .ok_or_else(|| "Purpur release metadata has no build number.".to_owned())?;
    let url = format!("https://api.purpurmc.org/v2/purpur/{version}/{build}/download");
    let checksum = response
        .get("md5")
        .and_then(Value::as_str)
        .unwrap_or_default();
    download_checked(&url, &directory.join("server.jar"), "md5", checksum)?;
    meta.set("jar_build", Value::from(build));
    if !checksum.is_empty() {
        meta.set("jar_md5", Value::String(checksum.into()));
    }
    meta.set("fajl", Value::String("server.jar".into()));
    Ok(())
}

fn create_fabric(version: &str, directory: &Path, meta: &mut ServerMeta) -> Result<(), String> {
    let loaders = get_json("https://meta.fabricmc.net/v2/versions/loader")?;
    let installers = get_json("https://meta.fabricmc.net/v2/versions/installer")?;
    let loader = first_stable_version(&loaders)
        .ok_or_else(|| "No stable Fabric loader version was found.".to_owned())?;
    let installer = first_stable_version(&installers)
        .ok_or_else(|| "No stable Fabric installer version was found.".to_owned())?;
    let url = format!(
        "https://meta.fabricmc.net/v2/versions/loader/{version}/{loader}/{installer}/server/jar"
    );
    download(&url, &directory.join("server.jar"))?;
    meta.set("jar_loader_version", Value::String(loader.into()));
    meta.set("jar_installer_version", Value::String(installer.into()));
    meta.set("fajl", Value::String("server.jar".into()));
    Ok(())
}

fn first_stable_version(items: &Value) -> Option<&str> {
    items.as_array()?.iter().find_map(|item| {
        (item.get("stable").and_then(Value::as_bool) == Some(true))
            .then(|| item.get("version").and_then(Value::as_str))
            .flatten()
    })
}

fn create_forge(
    paths: &AppPaths,
    kind: ServerType,
    version: &str,
    directory: &Path,
    meta: &mut ServerMeta,
    progress: &impl Fn(&str, i32),
) -> Result<(), String> {
    let (loader, url) = if kind == ServerType::Forge {
        let forge = forge_version(version)?
            .ok_or_else(|| format!("No Forge build found for Minecraft {version}."))?;
        let named = format!("{version}-{forge}");
        (
            named.clone(),
            format!(
                "https://maven.minecraftforge.net/net/minecraftforge/forge/{named}/forge-{named}-installer.jar"
            ),
        )
    } else {
        let neo = neoforge_version(version)?
            .ok_or_else(|| format!("No NeoForge build found for Minecraft {version}."))?;
        (
            neo.clone(),
            format!(
                "https://maven.neoforged.net/releases/net/neoforged/neoforge/{neo}/neoforge-{neo}-installer.jar"
            ),
        )
    };
    meta.set("jar_loader_version", Value::String(loader));
    let installer = directory.join("installer.jar");
    download(&url, &installer)?;
    let java_version = meta.value.get("java").and_then(Value::as_u64).unwrap_or(17) as u32;
    let java = download_java(paths, java_version)?;
    progress("Installing mod loader...", -1);
    let output = Command::new(java)
        .arg("-jar")
        .arg("installer.jar")
        .arg("--installServer")
        .current_dir(directory)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| format!("Starting loader installer: {e}"))?;
    let _ = fs::remove_file(&installer);
    let _ = fs::remove_file(directory.join("installer.jar.log"));
    if !output.status.success() {
        let text = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        let lines = text
            .lines()
            .chain(stderr.lines())
            .filter(|line| !line.trim().is_empty())
            .collect::<Vec<_>>();
        let tail = lines
            .iter()
            .rev()
            .take(15)
            .rev()
            .copied()
            .collect::<Vec<_>>()
            .join("\n");
        return Err(format!("Mod loader installation failed.\n{tail}"));
    }
    meta.set("fajl", Value::String("server.jar".into()));
    Ok(())
}

fn create_bedrock(version: &str, directory: &Path, meta: &mut ServerMeta) -> Result<(), String> {
    let (url, latest) = crate::versions::bedrock_info()?;
    if version != "latest" && version != latest {
        return Err(
            "The selected Bedrock version is no longer the latest available release.".into(),
        );
    }
    let zip_path = directory.join("bedrock.zip");
    download(&url, &zip_path)?;
    let result = extract_zip(&zip_path, directory);
    let _ = fs::remove_file(zip_path);
    result?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let executable = directory.join("bedrock_server");
        let mut permissions = fs::metadata(&executable)
            .map_err(|error| format!("Reading Bedrock server permissions: {error}"))?
            .permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(&executable, permissions)
            .map_err(|error| format!("Making Bedrock server executable: {error}"))?;
    }
    meta.set("verzio", Value::String(latest));
    Ok(())
}

fn create_pumpkin(directory: &Path, meta: &mut ServerMeta) -> Result<(), String> {
    let release = latest_pumpkin()?;
    let (url, expected_sha, version) = pumpkin_asset(&release)?;
    let filename = if cfg!(windows) {
        "pumpkin.exe"
    } else {
        "pumpkin"
    };
    download_checked(&url, &directory.join(filename), "sha256", &expected_sha)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let file = directory.join(filename);
        let mut permissions = fs::metadata(&file)
            .map_err(|e| format!("Reading PumpkinMC permissions: {e}"))?
            .permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(file, permissions)
            .map_err(|e| format!("Making PumpkinMC executable: {e}"))?;
    }
    meta.set("fajl", Value::String(filename.into()));
    meta.set("verzio", Value::String("latest".into()));
    meta.set("jar_version", Value::String(version));
    meta.set("jar_sha256", Value::String(expected_sha));
    Ok(())
}

pub fn server_update(path: &Path) -> Result<Option<String>, String> {
    let mut meta = ServerMeta::load(path)?;
    let kind = meta
        .kind()
        .ok_or_else(|| "Unknown server type.".to_owned())?;
    let version = meta.version().to_owned();
    let display: String;
    match kind {
        ServerType::Paper => {
            let (build, url, hash) = paper_latest(&version)?;
            if meta
                .value
                .get("jar_build")
                .and_then(Value::as_u64)
                .unwrap_or(0)
                >= build
            {
                return Ok(None);
            }

            let hash = if hash.is_empty() { String::new() } else { hash };
            download_checked(&url, &path.join("server.jar.update"), "sha256", &hash)?;
            fs::rename(path.join("server.jar.update"), path.join("server.jar"))
                .map_err(|e| format!("Installing Paper update: {e}"))?;
            meta.set("jar_build", Value::from(build));
            if !hash.is_empty() {
                meta.set("jar_sha256", Value::String(hash));
            }
            display = build.to_string();
        }
        ServerType::Purpur => {
            let response = get_json(&format!(
                "https://api.purpurmc.org/v2/purpur/{version}/latest"
            ))?;
            let build = response.get("build").and_then(Value::as_u64).unwrap_or(0);
            if meta
                .value
                .get("jar_build")
                .and_then(Value::as_u64)
                .unwrap_or(0)
                >= build
            {
                return Ok(None);
            }
            let hash = response
                .get("md5")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let url = format!("https://api.purpurmc.org/v2/purpur/{version}/{build}/download");
            download_checked(&url, &path.join("server.jar.update"), "md5", hash)?;
            fs::rename(path.join("server.jar.update"), path.join("server.jar"))
                .map_err(|e| format!("Installing Purpur update: {e}"))?;
            meta.set("jar_build", Value::from(build));
            if !hash.is_empty() {
                meta.set("jar_md5", Value::String(hash.into()));
            }
            display = build.to_string();
        }
        ServerType::Fabric => {
            let loaders = get_json("https://meta.fabricmc.net/v2/versions/loader")?;
            let installers = get_json("https://meta.fabricmc.net/v2/versions/installer")?;
            let loader = first_stable_version(&loaders)
                .ok_or_else(|| "No stable Fabric loader version was found.".to_owned())?;
            let installer = first_stable_version(&installers)
                .ok_or_else(|| "No stable Fabric installer version was found.".to_owned())?;
            if meta.value.get("jar_loader_version").and_then(Value::as_str) == Some(loader)
                && meta
                    .value
                    .get("jar_installer_version")
                    .and_then(Value::as_str)
                    == Some(installer)
            {
                return Ok(None);
            }
            let url = format!(
                "https://meta.fabricmc.net/v2/versions/loader/{version}/{loader}/{installer}/server/jar"
            );
            download(&url, &path.join("server.jar.update"))?;
            fs::rename(path.join("server.jar.update"), path.join("server.jar"))
                .map_err(|e| format!("Installing Fabric update: {e}"))?;
            meta.set("jar_loader_version", Value::String(loader.into()));
            meta.set("jar_installer_version", Value::String(installer.into()));
            display = format!("Fabric {loader}");
        }
        ServerType::Forge | ServerType::Neoforge => {
            let (loader, url) = if kind == ServerType::Forge {
                let forge = forge_version(&version)?
                    .ok_or_else(|| format!("No Forge build found for Minecraft {version}."))?;
                let named = format!("{version}-{forge}");
                let url = format!(
                    "https://maven.minecraftforge.net/net/minecraftforge/forge/{named}/forge-{named}-installer.jar"
                );
                (named, url)
            } else {
                let neo = neoforge_version(&version)?
                    .ok_or_else(|| format!("No NeoForge build found for Minecraft {version}."))?;
                let url = format!(
                    "https://maven.neoforged.net/releases/net/neoforged/neoforge/{neo}/neoforge-{neo}-installer.jar"
                );
                (neo, url)
            };
            if meta.value.get("jar_loader_version").and_then(Value::as_str) == Some(loader.as_str())
            {
                return Ok(None);
            }
            let installer = path.join("installer.update.jar");
            download(&url, &installer)?;
            let paths = AppPaths::discover()?;
            let java_major = meta.value.get("java").and_then(Value::as_u64).unwrap_or(17) as u32;
            let java = download_java(&paths, java_major)?;
            let output = Command::new(java)
                .arg("-jar")
                .arg("installer.update.jar")
                .arg("--installServer")
                .current_dir(path)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .output()
                .map_err(|e| format!("Starting mod loader installer: {e}"))?;
            let _ = fs::remove_file(installer);
            let _ = fs::remove_file(path.join("installer.update.jar.log"));
            if !output.status.success() {
                return Err(format!(
                    "Mod loader installation failed: {}",
                    String::from_utf8_lossy(&output.stdout)
                ));
            }
            meta.set("jar_loader_version", Value::String(loader.clone()));
            display = loader;
        }
        ServerType::Pumpkin => {
            let release = latest_pumpkin()?;
            let (url, sha, version) = pumpkin_asset(&release)?;
            let filename =
                meta.value
                    .get("fajl")
                    .and_then(Value::as_str)
                    .unwrap_or(if cfg!(windows) {
                        "pumpkin.exe"
                    } else {
                        "pumpkin"
                    });
            let target = path.join(filename);
            if meta.value.get("jar_version").and_then(Value::as_str) == Some(version.as_str())
                && target.is_file()
                && crate::network::checksum(&target, "sha256")?.eq_ignore_ascii_case(&sha)
            {
                return Ok(None);
            }
            download_checked(
                &url,
                &path.join(format!("{filename}.update")),
                "sha256",
                &sha,
            )?;
            fs::rename(path.join(format!("{filename}.update")), &target)
                .map_err(|e| format!("Installing PumpkinMC update: {e}"))?;
            meta.set("jar_version", Value::String(version.clone()));
            meta.set("jar_sha256", Value::String(sha));
            display = version;
        }
        _ => return Ok(None),
    }
    meta.save()?;
    Ok(Some(display))
}

pub fn server_update_available(path: &Path) -> Result<Option<String>, String> {
    let mut meta = ServerMeta::load(path)?;
    let kind = meta
        .kind()
        .ok_or_else(|| "Unknown server type.".to_owned())?;
    let version = meta.version().to_owned();
    match kind {
        ServerType::Paper => {
            let (build, _, checksum) = paper_latest(&version)?;
            let installed = meta.value.get("jar_build").and_then(Value::as_u64);
            if installed.is_none() && !checksum.is_empty() {
                let file = path.join(
                    meta.value
                        .get("fajl")
                        .and_then(Value::as_str)
                        .unwrap_or("server.jar"),
                );
                if file.is_file()
                    && crate::network::checksum(&file, "sha256")?.eq_ignore_ascii_case(&checksum)
                {
                    meta.set("jar_build", Value::from(build));
                    meta.set("jar_sha256", Value::String(checksum));
                    meta.save()?;
                    return Ok(None);
                }
            }
            Ok((installed.unwrap_or(0) < build).then(|| build.to_string()))
        }
        ServerType::Purpur => {
            let response = get_json(&format!(
                "https://api.purpurmc.org/v2/purpur/{version}/latest"
            ))?;
            let build = response.get("build").and_then(Value::as_u64).unwrap_or(0);
            let checksum = response
                .get("md5")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let installed = meta.value.get("jar_build").and_then(Value::as_u64);
            if installed.is_none() && !checksum.is_empty() {
                let file = path.join(
                    meta.value
                        .get("fajl")
                        .and_then(Value::as_str)
                        .unwrap_or("server.jar"),
                );
                if file.is_file()
                    && crate::network::checksum(&file, "md5")?.eq_ignore_ascii_case(checksum)
                {
                    meta.set("jar_build", Value::from(build));
                    meta.set("jar_md5", Value::String(checksum.into()));
                    meta.save()?;
                    return Ok(None);
                }
            }
            Ok((installed.unwrap_or(0) < build).then(|| build.to_string()))
        }
        ServerType::Fabric => {
            let loaders = get_json("https://meta.fabricmc.net/v2/versions/loader")?;
            let installers = get_json("https://meta.fabricmc.net/v2/versions/installer")?;
            let loader = first_stable_version(&loaders)
                .ok_or_else(|| "No stable Fabric loader version was found.".to_owned())?;
            let installer = first_stable_version(&installers)
                .ok_or_else(|| "No stable Fabric installer version was found.".to_owned())?;
            let installed_loader = meta.value.get("jar_loader_version").and_then(Value::as_str);
            let installed_installer = meta
                .value
                .get("jar_installer_version")
                .and_then(Value::as_str);
            Ok(
                (installed_loader != Some(loader) || installed_installer != Some(installer))
                    .then(|| format!("Fabric {loader}")),
            )
        }
        ServerType::Forge | ServerType::Neoforge => {
            let latest = if kind == ServerType::Forge {
                forge_version(&version)?.map(|forge| format!("{version}-{forge}"))
            } else {
                neoforge_version(&version)?
            }
            .ok_or_else(|| format!("No stable {} version found.", kind.as_str()))?;
            let installed = meta
                .value
                .get("jar_loader_version")
                .and_then(Value::as_str)
                .or_else(|| meta.value.get("jar_version").and_then(Value::as_str))
                .unwrap_or_default();
            Ok((crate::versions::numeric_parts(installed)
                < crate::versions::numeric_parts(&latest))
            .then_some(latest))
        }
        ServerType::Pumpkin => {
            let release = latest_pumpkin()?;
            let (_, checksum, version) = pumpkin_asset(&release)?;
            let file = path.join(meta.value.get("fajl").and_then(Value::as_str).unwrap_or(
                if cfg!(windows) {
                    "pumpkin.exe"
                } else {
                    "pumpkin"
                },
            ));
            let current = meta.value.get("jar_version").and_then(Value::as_str);
            if current == Some(version.as_str())
                && file.is_file()
                && crate::network::checksum(&file, "sha256")?.eq_ignore_ascii_case(&checksum)
            {
                Ok(None)
            } else {
                Ok(Some(version))
            }
        }
        _ => Ok(None),
    }
}
