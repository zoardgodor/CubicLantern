use md5::Digest;
use serde_json::Value;
use std::fs;
use std::path::{Component, Path};

pub fn player_uuid(name: &str, online_mode: bool) -> Result<String, String> {
    if !online_mode {
        let mut digest = md5::Md5::digest(format!("OfflinePlayer:{name}").as_bytes()).to_vec();
        digest[6] = (digest[6] & 0x0f) | 0x30;
        digest[8] = (digest[8] & 0x3f) | 0x80;
        return Ok(format_uuid(&hex::encode(digest)));
    }
    let response = crate::network::get_json(&format!(
        "https://api.mojang.com/users/profiles/minecraft/{name}"
    ))
    .map_err(|error| {
        if error.contains("404") || error.contains("204") {
            "No Minecraft player with that name was found.".into()
        } else {
            error
        }
    })?;
    let id = response
        .get("id")
        .and_then(Value::as_str)
        .filter(|id| id.len() == 32 && id.bytes().all(|byte| byte.is_ascii_hexdigit()))
        .ok_or_else(|| "No Minecraft player with that name was found.".to_owned())?;
    Ok(format_uuid(id))
}

pub fn delete_player_data(server: &Path, name: &str) -> Result<usize, String> {
    let property_values = crate::properties::read(&server.join("server.properties"), true)?;
    let world_name = property_values
        .get("level-name")
        .map(String::as_str)
        .unwrap_or("world");
    let world_component = Path::new(world_name);
    if world_component.is_absolute()
        || world_component.components().any(|component| {
            matches!(
                component,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        })
    {
        return Err("The configured world directory must be inside the server directory.".into());
    }

    let online_mode = property_values
        .get("online-mode")
        .is_none_or(|value| value.eq_ignore_ascii_case("true"));
    let cached_uuid = fs::read_to_string(server.join("usercache.json"))
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|cache| {
            cache.as_array().and_then(|entries| {
                entries
                    .iter()
                    .find(|entry| {
                        entry
                            .get("name")
                            .and_then(Value::as_str)
                            .is_some_and(|cached| cached.eq_ignore_ascii_case(name))
                    })
                    .and_then(|entry| entry.get("uuid").and_then(Value::as_str))
                    .map(str::to_owned)
            })
        });
    let uuid = match cached_uuid {
        Some(uuid) => uuid,
        None if !online_mode => player_uuid(name, false)?,
        None => return Err("Could not determine the UUID of the player.".into()),
    };
    let uuid = uuid.replace('-', "").to_ascii_lowercase();
    if uuid.len() != 32 || !uuid.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("The cached player UUID is invalid.".into());
    }

    let world = server.join(world_component);
    let mut deleted = 0;
    for directory in ["playerdata", "stats", "advancements", "players"] {
        remove_player_files(&world.join(directory), &uuid, &mut deleted)?;
    }
    Ok(deleted)
}

fn remove_player_files(directory: &Path, uuid: &str, deleted: &mut usize) -> Result<(), String> {
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("Reading {}: {error}", directory.display())),
    };
    for entry in entries {
        let entry = entry.map_err(|error| format!("Reading player data entry: {error}"))?;
        let path = entry.path();
        let metadata = fs::symlink_metadata(&path)
            .map_err(|error| format!("Inspecting {}: {error}", path.display()))?;
        if metadata.file_type().is_symlink() {
            continue;
        }
        if metadata.is_dir() {
            remove_player_files(&path, uuid, deleted)?;
        } else if metadata.is_file() {
            let filename = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_ascii_lowercase();
            let file_uuid = filename
                .split('.')
                .next()
                .unwrap_or_default()
                .replace('-', "");
            if file_uuid == uuid {
                fs::remove_file(&path)
                    .map_err(|error| format!("Deleting {}: {error}", path.display()))?;
                *deleted += 1;
            }
        }
    }
    Ok(())
}

fn format_uuid(id: &str) -> String {
    format!(
        "{}-{}-{}-{}-{}",
        &id[0..8],
        &id[8..12],
        &id[12..16],
        &id[16..20],
        &id[20..32]
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_deterministic_offline_uuid_v3() {
        let a = player_uuid("Steve", false).unwrap();
        assert_eq!(a, player_uuid("Steve", false).unwrap());
        assert_eq!(&a[14..15], "3");
        assert!(a.contains('-'));
    }

    #[test]
    fn deletes_only_the_selected_players_saved_files() {
        let server = std::env::temp_dir().join(format!(
            "cubiclantern-player-data-{}-{}",
            std::process::id(),
            uuid::Uuid::new_v4()
        ));
        let world = server.join("world");
        let selected_uuid = player_uuid("Steve", false).unwrap();
        let other_uuid = player_uuid("Alex", false).unwrap();
        fs::create_dir_all(world.join("playerdata")).unwrap();
        fs::create_dir_all(world.join("stats")).unwrap();
        fs::write(server.join("server.properties"), "online-mode=false\n").unwrap();
        fs::write(
            world
                .join("playerdata")
                .join(format!("{}.dat", selected_uuid.replace('-', ""))),
            [],
        )
        .unwrap();
        fs::write(world.join("stats").join(format!("{other_uuid}.json")), []).unwrap();

        assert_eq!(delete_player_data(&server, "Steve").unwrap(), 1);
        assert!(
            !world
                .join("playerdata")
                .join(format!("{}.dat", selected_uuid.replace('-', "")))
                .exists()
        );
        assert!(
            world
                .join("stats")
                .join(format!("{other_uuid}.json"))
                .exists()
        );

        fs::remove_dir_all(server).unwrap();
    }
}
