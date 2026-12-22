use crate::metadata::{ServerMeta, ServerType};
use crate::properties;
use chrono::Local;
use serde_json::Value;
use std::fs::{self, File};
use std::io;
use std::path::{Component, Path, PathBuf};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

pub fn world_directories(server: &Path, kind: ServerType) -> Result<Vec<PathBuf>, String> {
    let default = if kind == ServerType::Bedrock {
        "Bedrock level"
    } else {
        "world"
    };
    let properties = properties::read(
        &server.join("server.properties"),
        kind != ServerType::Bedrock,
    )?;
    let world = properties
        .get("level-name")
        .map(String::as_str)
        .unwrap_or(default);
    if Path::new(world).is_absolute()
        || Path::new(world).components().any(|part| {
            matches!(
                part,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        })
    {
        return Err("The configured world directory must be inside the server directory.".into());
    }
    if kind == ServerType::Bedrock {
        Ok(vec![server.join("worlds").join(world)])
    } else {
        Ok(vec![
            server.join(world),
            server.join(format!("{world}_nether")),
            server.join(format!("{world}_the_end")),
        ])
    }
}

pub fn create_backup(server: &Path, meta: &ServerMeta) -> Result<PathBuf, String> {
    let backup = meta
        .value
        .get("backup")
        .and_then(Value::as_object)
        .ok_or_else(|| "Backup settings are missing.".to_owned())?;
    let backup_dir = backup
        .get("mappa")
        .and_then(Value::as_str)
        .map(PathBuf::from)
        .unwrap_or_else(|| server.join("backups"));
    fs::create_dir_all(&backup_dir).map_err(|e| format!("Creating backup directory: {e}"))?;
    let worlds = world_directories(
        server,
        meta.kind()
            .ok_or_else(|| "Unknown server type.".to_owned())?,
    )?;
    let worlds = worlds
        .into_iter()
        .filter(|path| path.exists())
        .collect::<Vec<_>>();
    if worlds.is_empty() {
        return Err("There are no world files to back up.".into());
    }
    let tag = backup
        .get("elo_tag")
        .and_then(Value::as_str)
        .unwrap_or("backup");
    let tag = sanitize_tag(tag);
    let destination = backup_dir.join(format!(
        "{}_{}.zip",
        tag,
        Local::now().format("%Y%m%d_%H%M%S")
    ));
    let file = File::create(&destination).map_err(|e| format!("Creating backup: {e}"))?;
    let mut archive = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    for world in worlds {
        add_tree(&mut archive, server, &world, options)?;
    }
    archive
        .finish()
        .map_err(|e| format!("Finishing backup: {e}"))?;

    let keep = backup
        .get("megtart")
        .and_then(Value::as_u64)
        .unwrap_or(1)
        .max(1) as usize;
    let mut previous = fs::read_dir(&backup_dir)
        .map_err(|e| format!("Reading backup directory: {e}"))?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with(&format!("{tag}_")) && name.ends_with(".zip"))
        })
        .collect::<Vec<_>>();
    previous.sort_by_key(|path| {
        fs::metadata(path)
            .and_then(|metadata| metadata.modified())
            .ok()
    });
    previous.reverse();
    for obsolete in previous.into_iter().skip(keep) {
        let _ = fs::remove_file(obsolete);
    }
    Ok(destination)
}

fn add_tree(
    archive: &mut ZipWriter<File>,
    server: &Path,
    directory: &Path,
    options: SimpleFileOptions,
) -> Result<(), String> {
    let entries = fs::read_dir(directory)
        .map_err(|e| format!("Reading world directory {}: {e}", directory.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        let name = entry.file_name();
        if name == "session.lock" {
            continue;
        }
        let metadata = fs::symlink_metadata(&path)
            .map_err(|e| format!("Inspecting {}: {e}", path.display()))?;
        if metadata.file_type().is_symlink() {
            continue;
        }
        if metadata.is_dir() {
            add_tree(archive, server, &path, options)?;
            continue;
        }
        if !metadata.is_file() {
            continue;
        }
        let relative = path
            .strip_prefix(server)
            .map_err(|e| format!("World path escapes server directory: {e}"))?;
        archive
            .start_file(relative.to_string_lossy().replace('\\', "/"), options)
            .map_err(|e| format!("Adding world file to backup: {e}"))?;
        let mut file = File::open(&path).map_err(|e| format!("Opening {}: {e}", path.display()))?;
        io::copy(&mut file, archive).map_err(|e| format!("Backing up {}: {e}", path.display()))?;
    }
    Ok(())
}

fn sanitize_tag(tag: &str) -> String {
    let clean = tag
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' {
                ch
            } else {
                '_'
            }
        })
        .collect::<String>()
        .trim_matches('_')
        .to_owned();
    if clean.is_empty() {
        "backup".into()
    } else {
        clean
    }
}

pub fn transfer_server(
    source: &Path,
    destination: &Path,
    new_meta: &mut ServerMeta,
    base_name: &str,
) -> Result<(), String> {
    let old = ServerMeta::load(source)?;
    let kind = old
        .kind()
        .ok_or_else(|| "Unknown source server type.".to_owned())?;
    for world in world_directories(source, kind)? {
        if !world.exists() {
            continue;
        }
        let resolved = world
            .canonicalize()
            .map_err(|e| format!("Resolving world directory: {e}"))?;
        let root = source
            .canonicalize()
            .map_err(|e| format!("Resolving source server directory: {e}"))?;
        let relative = resolved
            .strip_prefix(&root)
            .map_err(|_| "The configured world folder is outside the source server.".to_owned())?;
        copy_tree(&resolved, &destination.join(relative))?;
    }
    let files = [
        "server.properties",
        "ops.json",
        "whitelist.json",
        "banned-ips.json",
        "banned-players.json",
        "server-icon.png",
    ];
    for file in files {
        copy_file_if_exists(source, destination, file)?;
    }
    if kind == ServerType::Bedrock {
        for file in ["allowlist.json", "permissions.json"] {
            copy_file_if_exists(source, destination, file)?;
        }
    }
    for key in [
        "ram",
        "playitcim",
        "alagut",
        "pinggy",
        "pinggyertesites",
        "backup",
        "jatekosok",
    ] {
        if let Some(value) = old.value.get(key) {
            new_meta.value[key] = value.clone();
        }
    }
    if new_meta
        .value
        .pointer("/backup/mappa")
        .and_then(Value::as_str)
        .is_some_and(|path| Path::new(path) == source.join("backups"))
    {
        new_meta.value["backup"]["mappa"] =
            Value::String(destination.join("backups").to_string_lossy().into_owned());
    }
    new_meta.set("atvitel_alapnev", Value::String(base_name.into()));
    new_meta.save()
}

fn copy_file_if_exists(source: &Path, destination: &Path, name: &str) -> Result<(), String> {
    let from = source.join(name);
    if from.is_file() {
        fs::copy(&from, destination.join(name))
            .map_err(|e| format!("Copying {}: {e}", from.display()))?;
    }
    Ok(())
}

fn copy_tree(source: &Path, destination: &Path) -> Result<(), String> {
    fs::create_dir_all(destination)
        .map_err(|e| format!("Creating {}: {e}", destination.display()))?;
    for entry in fs::read_dir(source).map_err(|e| format!("Reading {}: {e}", source.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        if entry.file_name() == "session.lock" {
            continue;
        }
        let from = entry.path();
        let to = destination.join(entry.file_name());
        let metadata = fs::symlink_metadata(&from)
            .map_err(|e| format!("Inspecting {}: {e}", from.display()))?;
        if metadata.file_type().is_symlink() {
            #[cfg(unix)]
            std::os::unix::fs::symlink(
                fs::read_link(&from).map_err(|e| format!("Reading symlink: {e}"))?,
                &to,
            )
            .map_err(|e| format!("Copying symlink: {e}"))?;
            #[cfg(windows)]
            return Err("Copying world symbolic links is not supported on Windows.".into());
        } else if metadata.is_dir() {
            copy_tree(&from, &to)?;
        } else if metadata.is_file() {
            fs::copy(&from, &to).map_err(|e| format!("Copying {}: {e}", from.display()))?;
        }
    }
    Ok(())
}
