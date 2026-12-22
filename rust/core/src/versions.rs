use crate::metadata::ServerType;
use crate::network::{get_json, get_text};
use regex::Regex;
use serde_json::Value;
use std::collections::BTreeSet;
use std::time::Duration;

const MOJANG_MANIFEST: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";

pub fn numeric_parts(value: &str) -> Vec<u64> {
    let mut output = Vec::new();
    let mut digits = String::new();
    for ch in value.chars() {
        if ch.is_ascii_digit() {
            digits.push(ch);
        } else if !digits.is_empty() {
            output.push(digits.parse().unwrap_or(0));
            digits.clear();
        }
    }
    if !digits.is_empty() {
        output.push(digits.parse().unwrap_or(0));
    }
    output
}

pub fn stable_version(value: &str) -> bool {
    let parts = value.split('.').collect::<Vec<_>>();
    parts.len() >= 2
        && parts
            .iter()
            .all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit()))
}

fn sorted_versions(values: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut result = values
        .into_iter()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    result.sort_by(|a, b| numeric_parts(b).cmp(&numeric_parts(a)));
    result
}

pub fn mojang_manifest() -> Result<Value, String> {
    get_json(MOJANG_MANIFEST)
}

pub fn mojang_version(version: &str) -> Result<Value, String> {
    let manifest = mojang_manifest()?;
    let entries = manifest
        .get("versions")
        .and_then(Value::as_array)
        .ok_or_else(|| "Mojang version manifest has no version list.".to_owned())?;
    let entry = entries
        .iter()
        .find(|entry| entry.get("id").and_then(Value::as_str) == Some(version))
        .ok_or_else(|| format!("Minecraft version {version} is unavailable."))?;
    let url = entry
        .get("url")
        .and_then(Value::as_str)
        .ok_or_else(|| "Mojang version metadata has no URL.".to_owned())?;
    get_json(url)
}

pub fn java_major(version: &str) -> u32 {
    if let Ok(info) = mojang_version(version)
        && let Some(major) = info
            .get("javaVersion")
            .and_then(|entry| entry.get("majorVersion"))
            .and_then(Value::as_u64)
    {
        return major as u32;
    }
    let parts = numeric_parts(version);
    if parts.first().copied().unwrap_or_default() >= 26 {
        25
    } else if parts.as_slice() >= &[1, 20, 5] {
        21
    } else if parts.as_slice() >= &[1, 17] {
        17
    } else {
        8
    }
}

pub fn versions_for(kind: ServerType) -> Result<Vec<String>, String> {
    match kind {
        ServerType::Vanilla => {
            let manifest = mojang_manifest()?;
            Ok(manifest
                .get("versions")
                .and_then(Value::as_array)
                .ok_or_else(|| "Mojang version manifest has no version list.".to_owned())?
                .iter()
                .filter(|version| version.get("type").and_then(Value::as_str) == Some("release"))
                .filter_map(|version| version.get("id").and_then(Value::as_str).map(str::to_owned))
                .collect())
        }
        ServerType::Paper => {
            let response = get_json("https://fill.papermc.io/v3/projects/paper")?;
            let versions = response
                .get("versions")
                .ok_or_else(|| "Paper API response has no version list.".to_owned())?;
            let collected = match versions {
                Value::Array(values) => values
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect(),
                Value::Object(groups) => groups
                    .values()
                    .filter_map(Value::as_array)
                    .flat_map(|values| values.iter().filter_map(Value::as_str).map(str::to_owned))
                    .collect(),
                _ => Vec::new(),
            };
            Ok(sorted_versions(
                collected
                    .into_iter()
                    .filter(|version| stable_version(version)),
            ))
        }
        ServerType::Purpur => {
            let response = get_json("https://api.purpurmc.org/v2/purpur")?;
            Ok(sorted_versions(
                strings_at(&response, "versions")?
                    .into_iter()
                    .filter(|v| stable_version(v)),
            ))
        }
        ServerType::Fabric => {
            let response = get_json("https://meta.fabricmc.net/v2/versions/game")?;
            Ok(response
                .as_array()
                .ok_or_else(|| "Fabric API response has no version list.".to_owned())?
                .iter()
                .filter(|entry| entry.get("stable").and_then(Value::as_bool) == Some(true))
                .filter_map(|entry| {
                    entry
                        .get("version")
                        .and_then(Value::as_str)
                        .map(str::to_owned)
                })
                .collect())
        }
        ServerType::Forge => {
            let promos = forge_promotions()?;
            let mut versions = BTreeSet::new();
            for key in promos.keys() {
                if let Some(mc) = key
                    .strip_suffix("-latest")
                    .or_else(|| key.strip_suffix("-recommended"))
                    && stable_version(mc)
                    && numeric_parts(mc).as_slice() >= &[1, 12, 2]
                {
                    versions.insert(mc.to_owned());
                }
            }
            Ok(sorted_versions(versions))
        }
        ServerType::Neoforge => Ok(sorted_versions(neoforge_versions()?.into_keys())),
        ServerType::Bedrock => bedrock_info().map(|(_, version)| vec![version]),
        ServerType::Pumpkin => Ok(vec!["latest".into()]),
    }
}

pub fn forge_promotions() -> Result<serde_json::Map<String, Value>, String> {
    get_json("https://files.minecraftforge.net/net/minecraftforge/forge/promotions_slim.json")?
        .get("promos")
        .and_then(Value::as_object)
        .cloned()
        .ok_or_else(|| "Forge promotion metadata has no promos object.".to_owned())
}

pub fn forge_version(mc: &str) -> Result<Option<String>, String> {
    let promos = forge_promotions()?;
    Ok(promos
        .get(&format!("{mc}-recommended"))
        .or_else(|| promos.get(&format!("{mc}-latest")))
        .and_then(Value::as_str)
        .map(str::to_owned))
}

pub fn neoforge_versions() -> Result<std::collections::BTreeMap<String, Vec<String>>, String> {
    let xml = get_text(
        "https://maven.neoforged.net/releases/net/neoforged/neoforge/maven-metadata.xml",
        Duration::from_secs(30),
    )?;
    let version_regex = Regex::new(r"<version>([^<]+)</version>").unwrap();
    let mut result = std::collections::BTreeMap::<String, Vec<String>>::new();
    for capture in version_regex.captures_iter(&xml) {
        let version = &capture[1];
        if version.contains("alpha") || version.contains("snapshot") {
            continue;
        }
        let Some((mc_major, mc_minor)) =
            version.split_once('-').map(|(a, b)| (a, b)).or_else(|| {
                let parts = version.split('.').collect::<Vec<_>>();
                (parts.len() >= 2).then(|| (parts[0], parts[1]))
            })
        else {
            continue;
        };
        let parts = mc_major.split('.').collect::<Vec<_>>();
        let (Ok(first), Ok(second)) = (
            parts[0].parse::<u32>(),
            mc_minor.split('.').next().unwrap_or("").parse::<u32>(),
        ) else {
            continue;
        };
        if first < 20 {
            continue;
        }
        let mc = if first < 26 {
            if second == 0 {
                format!("1.{first}")
            } else {
                format!("1.{first}.{second}")
            }
        } else {
            format!("{first}.{second}")
        };
        result.entry(mc).or_default().push(version.to_owned());
    }
    Ok(result)
}

pub fn neoforge_version(mc: &str) -> Result<Option<String>, String> {
    let versions = neoforge_versions()?;
    let Some(entries) = versions.get(mc) else {
        return Ok(None);
    };
    let selected = entries
        .iter()
        .rev()
        .find(|version| !version.contains("beta"))
        .or_else(|| entries.last())
        .cloned();
    Ok(selected)
}

pub fn bedrock_info() -> Result<(String, String), String> {
    let data =
        get_json("https://net-secondary.web.minecraft-services.net/api/v1.0/download/links")?;
    let links = data
        .pointer("/result/links")
        .and_then(Value::as_array)
        .ok_or_else(|| "Bedrock download service returned no links.".to_owned())?;
    let download_type = if cfg!(target_os = "windows") {
        "serverBedrockWindows"
    } else if cfg!(target_os = "linux") {
        "serverBedrockLinux"
    } else {
        return Err("The Bedrock server is not available for this platform.".into());
    };
    for link in links {
        if link.get("downloadType").and_then(Value::as_str) == Some(download_type) {
            let url = link
                .get("downloadUrl")
                .and_then(Value::as_str)
                .ok_or_else(|| "Bedrock download link has no URL.".to_owned())?;
            let re = Regex::new(r"bedrock-server-([\d\.]+)\.zip").unwrap();
            let version = re
                .captures(url)
                .map(|capture| capture[1].to_owned())
                .unwrap_or_else(|| "latest".into());
            return Ok((url.to_owned(), version));
        }
    }
    Err("Bedrock server download link was not found for this platform.".into())
}

fn strings_at(value: &Value, key: &str) -> Result<Vec<String>, String> {
    value
        .get(key)
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .ok_or_else(|| format!("API response has no {key} list."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_numeric_version_parts() {
        assert_eq!(numeric_parts("1.20.5-pre1"), vec![1, 20, 5, 1]);
        assert!(stable_version("1.21.1"));
        assert!(!stable_version("1.21-pre1"));
    }

    #[test]
    fn compares_versions_by_numeric_segments() {
        assert!(numeric_parts("1.20.10") > numeric_parts("1.20.9"));
    }
}
