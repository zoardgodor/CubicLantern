use reqwest::blocking::{Client, Response};
use reqwest::header::ACCEPT;
use reqwest::redirect::{Attempt, Policy};
use serde_json::Value;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;
use std::thread;
use std::time::Duration;
use url::Url;

const USER_AGENT_VALUE: &str = "Mozilla/5.0 (compatible; CubicLantern/2.0)";
const TRUSTED_HOSTS: &[&str] = &[
    "adoptium.net",
    "github.com",
    "githubusercontent.com",
    "zoardgodor.github.io",
    "cubiclantern.xyz",
    "mojang.com",
    "minecraft.net",
    "minecraft-services.net",
    "minecraft.azureedge.net",
    "papermc.io",
    "purpurmc.org",
    "fabricmc.net",
    "minecraftforge.net",
    "neoforged.net",
    "playit.gg",
];

pub fn trusted_url(value: &str) -> bool {
    let Ok(url) = Url::parse(value) else {
        return false;
    };
    if url.scheme() != "https"
        || url.username() != ""
        || url.password().is_some()
        || url.port().is_some_and(|port| port != 443)
    {
        return false;
    }
    let Some(host) = url.host_str().map(|host| host.to_ascii_lowercase()) else {
        return false;
    };
    TRUSTED_HOSTS
        .iter()
        .any(|domain| host == *domain || host.ends_with(&format!(".{domain}")))
}

fn redirect_policy() -> Policy {
    Policy::custom(|attempt: Attempt<'_>| {
        if attempt.previous().len() >= 10 {
            return attempt.error("too many redirects");
        }
        if trusted_url(attempt.url().as_str()) {
            attempt.follow()
        } else {
            attempt.stop()
        }
    })
}

pub fn client(timeout: Duration) -> Result<Client, String> {
    Client::builder()
        .user_agent(USER_AGENT_VALUE)
        .timeout(timeout)
        .redirect(redirect_policy())
        .build()
        .map_err(|error| format!("Creating HTTPS client: {error}"))
}

fn get_response(url: &str, timeout: Duration) -> Result<Response, String> {
    if !trusted_url(url) {
        return Err("The URL is not from a trusted download source.".into());
    }
    client(timeout)?
        .get(url)
        .send()
        .and_then(Response::error_for_status)
        .map_err(|error| format!("Request failed: {error}"))
}

pub fn get_json(url: &str) -> Result<Value, String> {
    get_response(url, Duration::from_secs(30))?
        .json()
        .map_err(|error| format!("Parsing response from {url}: {error}"))
}

pub fn get_text(url: &str, timeout: Duration) -> Result<String, String> {
    get_response(url, timeout)?
        .text()
        .map_err(|error| format!("Reading response from {url}: {error}"))
}

pub fn download(url: &str, destination: &Path) -> Result<(), String> {
    if !trusted_url(url) {
        return Err("The URL is not from a trusted download source.".into());
    }
    let parent = destination
        .parent()
        .ok_or_else(|| "Download destination has no parent directory.".to_owned())?;
    fs::create_dir_all(parent).map_err(|e| format!("Creating {}: {e}", parent.display()))?;
    let part = destination.with_file_name(format!(
        "{}.resz",
        destination
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
    ));
    let mut last_error = None;
    for attempt in 0..3 {
        let result = (|| {
            let mut response = get_response(url, Duration::from_secs(60))?;
            let mut file =
                File::create(&part).map_err(|e| format!("Creating download file: {e}"))?;
            let mut buffer = [0_u8; 65536];
            loop {
                let read = response
                    .read(&mut buffer)
                    .map_err(|e| format!("Reading download: {e}"))?;
                if read == 0 {
                    break;
                }
                file.write_all(&buffer[..read])
                    .map_err(|e| format!("Writing download: {e}"))?;
            }
            file.sync_all()
                .map_err(|e| format!("Flushing download: {e}"))?;
            fs::rename(&part, destination).map_err(|e| format!("Installing download: {e}"))
        })();
        match result {
            Ok(()) => return Ok(()),
            Err(error) => {
                let _ = fs::remove_file(&part);
                last_error = Some(error);
                if attempt < 2 {
                    thread::sleep(Duration::from_secs(1 << attempt));
                }
            }
        }
    }
    Err(last_error.unwrap_or_else(|| "Download failed.".into()))
}

pub fn checksum(path: &Path, algorithm: &str) -> Result<String, String> {
    let mut file = File::open(path).map_err(|e| format!("Opening {}: {e}", path.display()))?;
    let mut buffer = [0_u8; 65536];
    let output = match algorithm {
        "sha1" => {
            use sha1::Digest;
            let mut hasher = sha1::Sha1::new();
            loop {
                let count = file.read(&mut buffer).map_err(|e| e.to_string())?;
                if count == 0 {
                    break;
                }
                hasher.update(&buffer[..count]);
            }
            hex::encode(hasher.finalize())
        }
        "sha256" => {
            use sha2::Digest;
            let mut hasher = sha2::Sha256::new();
            loop {
                let count = file.read(&mut buffer).map_err(|e| e.to_string())?;
                if count == 0 {
                    break;
                }
                hasher.update(&buffer[..count]);
            }
            hex::encode(hasher.finalize())
        }
        "sha512" => {
            use sha2::Digest;
            let mut hasher = sha2::Sha512::new();
            loop {
                let count = file.read(&mut buffer).map_err(|e| e.to_string())?;
                if count == 0 {
                    break;
                }
                hasher.update(&buffer[..count]);
            }
            hex::encode(hasher.finalize())
        }
        "md5" => {
            use md5::Digest;
            let mut hasher = md5::Md5::new();
            loop {
                let count = file.read(&mut buffer).map_err(|e| e.to_string())?;
                if count == 0 {
                    break;
                }
                hasher.update(&buffer[..count]);
            }
            hex::encode(hasher.finalize())
        }
        other => return Err(format!("Unsupported checksum algorithm: {other}")),
    };
    Ok(output)
}

pub fn download_checked(
    url: &str,
    destination: &Path,
    algorithm: &str,
    expected: &str,
) -> Result<(), String> {
    download(url, destination)?;
    if !expected.is_empty() && !checksum(destination, algorithm)?.eq_ignore_ascii_case(expected) {
        let _ = fs::remove_file(destination);
        return Err(format!("Downloaded file {algorithm} checksum mismatch."));
    }
    Ok(())
}

pub fn github_asset_download_url(id: &Value) -> Result<String, String> {
    let id = id
        .as_u64()
        .ok_or_else(|| "GitHub release asset has no numeric ID.".to_owned())?;
    Ok(format!(
        "https://api.github.com/repos/Pumpkin-MC/Pumpkin/releases/assets/{id}"
    ))
}

pub fn github_api_json(url: &str) -> Result<Value, String> {
    if !trusted_url(url) {
        return Err("The URL is not from a trusted download source.".into());
    }
    client(Duration::from_secs(30))?
        .get(url)
        .header(ACCEPT, "application/vnd.github+json")
        .send()
        .and_then(Response::error_for_status)
        .and_then(Response::json)
        .map_err(|error| format!("GitHub request failed: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trusts_only_https_hosts_and_subdomains() {
        assert!(trusted_url("https://piston-data.mojang.com/file"));
        assert!(trusted_url("https://api.papermc.io/file"));
        assert!(trusted_url("https://cubiclantern.xyz/version.txt"));
        assert!(trusted_url("https://www.cubiclantern.xyz/version.txt"));
        assert!(!trusted_url("http://mojang.com/file"));
        assert!(!trusted_url("https://mojang.com.attacker.example/file"));
        assert!(!trusted_url("https://user@github.com/file"));
        assert!(!trusted_url("https://github.com:444/file"));
    }
}
