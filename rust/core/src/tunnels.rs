use crate::config::AppPaths;
use crate::network::{client, download, get_json};
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use uuid::Uuid;

pub fn playit_binary(paths: &AppPaths) -> Result<PathBuf, String> {
    let name = if cfg!(windows) {
        "playit.exe"
    } else {
        "playit"
    };
    let binary = paths.playit.join(name);
    if binary.is_file() {
        return Ok(binary);
    }
    let release =
        get_json("https://api.github.com/repos/playit-cloud/playit-agent/releases/latest")?;
    let asset_name = match (cfg!(target_os = "windows"), cfg!(target_arch = "aarch64")) {
        (true, false) => "playit-windows-x86_64-signed.exe",
        (true, true) => "playit-windows-aarch64-signed.exe",
        (false, false) => "playit-linux-amd64",
        (false, true) => "playit-linux-aarch64",
    };
    let asset = release
        .get("assets")
        .and_then(Value::as_array)
        .and_then(|assets| {
            assets
                .iter()
                .find(|asset| asset.get("name").and_then(Value::as_str) == Some(asset_name))
        });
    let url = asset
        .and_then(|asset| asset.get("browser_download_url"))
        .and_then(Value::as_str)
        .unwrap_or(match (cfg!(target_os = "windows"), cfg!(target_arch = "aarch64")) {
            (true, _) => "https://github.com/playit-cloud/playit-agent/releases/latest/download/playit-windows-x86_64-signed.exe",
            (false, true) => "https://github.com/playit-cloud/playit-agent/releases/latest/download/playit-linux-aarch64",
            (false, false) => "https://github.com/playit-cloud/playit-agent/releases/latest/download/playit-linux-amd64",
        });
    download(url, &binary)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = fs::metadata(&binary)
            .map_err(|e| format!("Reading Playit agent permissions: {e}"))?
            .permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(&binary, permissions)
            .map_err(|e| format!("Making Playit agent executable: {e}"))?;
    }
    Ok(binary)
}

pub fn playit_secret_path(paths: &AppPaths, server_path: &Path) -> Result<PathBuf, String> {
    use sha2::Digest;
    let resolved = server_path
        .canonicalize()
        .map_err(|e| format!("Resolving server directory: {e}"))?;
    let id = hex::encode(sha2::Sha256::digest(resolved.to_string_lossy().as_bytes()));
    Ok(paths.playit.join(format!("agent_{}.secret", &id[..16])))
}

pub fn new_playit_claim() -> (String, String) {
    let code = Uuid::new_v4().simple().to_string()[..10].to_owned();
    let claim_url = format!("https://playit.gg/claim/{code}");
    (code, claim_url)
}

pub fn claim_playit_key(code: &str) -> Result<String, String> {
    let client = client(Duration::from_secs(15))?;
    let deadline = Instant::now() + Duration::from_secs(300);
    let claim = json!({
        "code": code,
        "agent_type": "self-managed",
        "version": "CubicLantern",
    });
    loop {
        if Instant::now() >= deadline {
            return Err("Timed out waiting for playit account approval.".into());
        }
        let state = client
            .post("https://api.playit.gg/claim/setup")
            .json(&claim)
            .send()
            .and_then(reqwest::blocking::Response::error_for_status)
            .and_then(reqwest::blocking::Response::json::<Value>)
            .map_err(|e| format!("Playit claim request failed: {e}"))?;
        let state = state.get("data").unwrap_or(&state);
        match state.as_str().unwrap_or_default() {
            "UserAccepted" => break,
            "UserRejected" => return Err("The playit agent claim was rejected.".into()),
            "WaitingForUserVisit" | "WaitingForUser" => {
                std::thread::sleep(Duration::from_secs(2));
            }
            _ => return Err(format!("Unexpected playit claim response: {state}")),
        }
    }
    loop {
        if Instant::now() >= deadline {
            return Err("Timed out while receiving the playit agent key.".into());
        }
        let response = client
            .post("https://api.playit.gg/claim/exchange")
            .json(&json!({"code": code}))
            .send()
            .and_then(reqwest::blocking::Response::error_for_status)
            .and_then(reqwest::blocking::Response::json::<Value>);
        match response {
            Ok(response) => {
                let key = response
                    .pointer("/data/secret_key")
                    .and_then(Value::as_str)
                    .ok_or_else(|| "Playit did not return an agent secret.".to_owned())?;
                return Ok(key.to_owned());
            }
            Err(error) if error.to_string().contains("NotAccepted") => {
                std::thread::sleep(Duration::from_secs(2));
            }
            Err(error) => return Err(format!("Playit key exchange failed: {error}")),
        }
    }
}

pub fn save_playit_key(path: &Path, key: &str) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| "Playit key path has no parent directory.".to_owned())?;
    fs::create_dir_all(parent).map_err(|e| format!("Creating playit directory: {e}"))?;
    let temporary = path.with_extension("secret.tmp");
    fs::write(&temporary, format!("{}\n", key.trim()))
        .map_err(|e| format!("Saving Playit key: {e}"))?;
    fs::rename(temporary, path).map_err(|e| format!("Installing Playit key: {e}"))
}

pub fn pinggy_binary(paths: &AppPaths) -> Option<PathBuf> {
    let name = if cfg!(windows) {
        "pinggy.exe"
    } else {
        "pinggy"
    };
    let candidates = [
        paths.pinggy.join(name),
        std::env::current_dir().ok()?.join(name),
    ];
    candidates
        .into_iter()
        .find(|path| path.is_file())
        .or_else(|| {
            std::env::var_os("PATH").and_then(|path| {
                std::env::split_paths(&path)
                    .map(|directory| directory.join(name))
                    .find(|path| path.is_file())
            })
        })
}

pub fn pinggy_import(paths: &AppPaths, source: &Path) -> Result<PathBuf, String> {
    let destination = paths.pinggy.join(if cfg!(windows) {
        "pinggy.exe"
    } else {
        "pinggy"
    });
    fs::create_dir_all(&paths.pinggy).map_err(|e| format!("Creating Pinggy directory: {e}"))?;
    fs::copy(source, &destination).map_err(|e| format!("Importing Pinggy binary: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = fs::metadata(&destination)
            .map_err(|e| format!("Reading Pinggy permissions: {e}"))?
            .permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(&destination, permissions)
            .map_err(|e| format!("Making Pinggy executable: {e}"))?;
    }
    Ok(destination)
}

pub fn pinggy_remove(paths: &AppPaths) -> Result<bool, String> {
    let path = paths.pinggy.join(if cfg!(windows) {
        "pinggy.exe"
    } else {
        "pinggy"
    });
    match fs::remove_file(path) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(format!("Deleting Pinggy binary: {error}")),
    }
}

pub fn pinggy_command(paths: &AppPaths, tunnel: &Value) -> Result<(PathBuf, Vec<String>), String> {
    let kind = tunnel.get("tipus").and_then(Value::as_str).unwrap_or("tcp");
    let default_port = match kind {
        "udp" => 19132,
        "http" => 8000,
        _ => 25565,
    };
    let port = tunnel
        .get("port")
        .and_then(Value::as_u64)
        .filter(|port| (1..=65535).contains(port))
        .unwrap_or(default_port);
    let target = format!("localhost:{port}");
    if let Some(program) = pinggy_binary(paths) {
        let endpoint = match kind {
            "udp" => "udp@free.pinggy.io",
            "http" => "free.pinggy.io",
            _ => "tcp@free.pinggy.io",
        };
        return Ok((
            program,
            vec![
                "-p".into(),
                "443".into(),
                format!("-R0:{target}"),
                endpoint.into(),
            ],
        ));
    }
    if kind == "udp" {
        return Err("Pinggy CLI is required for UDP tunnels.".into());
    }
    let ssh = find_in_path(if cfg!(windows) { "ssh.exe" } else { "ssh" })
        .ok_or_else(|| "Pinggy CLI or OpenSSH is required.".to_owned())?;
    let host = if kind == "http" {
        "free.pinggy.io"
    } else {
        "tcp@free.pinggy.io"
    };
    Ok((
        ssh,
        if cfg!(target_os = "linux") {
            vec![
                "-p".into(),
                "443".into(),
                "-o".into(),
                "StrictHostKeyChecking=no".into(),
                "-o".into(),
                "ServerAliveInterval=30".into(),
                format!("-R0:127.0.0.1:{port}"),
                host.into(),
            ]
        } else {
            vec![
                "-p".into(),
                "443".into(),
                format!("-R0:127.0.0.1:{port}"),
                host.into(),
            ]
        },
    ))
}

pub fn find_in_path(name: &str) -> Option<PathBuf> {
    std::env::var_os("PATH").and_then(|path| {
        std::env::split_paths(&path)
            .map(|directory| directory.join(name))
            .find(|path| path.is_file())
    })
}

pub fn terminal_command(
    program: &Path,
    args: &[String],
    cwd: &Path,
    title: &str,
) -> Result<(PathBuf, Vec<String>, Option<PathBuf>), String> {
    #[cfg(target_os = "windows")]
    {
        let _ = (cwd, title);
        Ok((program.to_path_buf(), args.to_vec(), None))
    }
    #[cfg(target_os = "linux")]
    {
        let pid_file = std::env::temp_dir().join(format!(
            "cubiclantern-pinggy-{}-{}.pid",
            std::process::id(),
            uuid::Uuid::new_v4()
        ));
        let shell_args = pinggy_shell_args(program, args, &pid_file);
        let terminals = [
            (
                "gnome-terminal",
                vec!["--wait".into(), "--title".into(), title.into(), "--".into()],
            ),
            (
                "konsole",
                vec![
                    "--nofork".into(),
                    "--workdir".into(),
                    cwd.to_string_lossy().into_owned(),
                    "-e".into(),
                ],
            ),
            ("xterm", vec!["-T".into(), title.into(), "-e".into()]),
            (
                "x-terminal-emulator",
                vec!["-T".into(), title.into(), "-e".into()],
            ),
        ];
        for (terminal, prefix) in terminals {
            if let Some(path) = find_in_path(terminal) {
                let mut command = prefix;
                command.push("sh".into());
                command.extend(shell_args);
                return Ok((path, command, Some(pid_file)));
            }
        }
        Ok((PathBuf::from("sh"), shell_args, Some(pid_file)))
    }
}

#[cfg(target_os = "linux")]
fn pinggy_shell_args(program: &Path, args: &[String], pid_file: &Path) -> Vec<String> {
    let launcher = [
        "pid_file=$1",
        "shift",
        "printf '%s\\n' \"$$\" > \"$pid_file\"",
        "child=",
        "cleanup() { trap - INT TERM HUP; if [ -n \"$child\" ]; then kill \"$child\" 2>/dev/null || true; wait \"$child\" 2>/dev/null || true; fi; rm -f \"$pid_file\"; exit 0; }",
        "trap cleanup INT TERM HUP",
        "while :; do \"$@\" & child=$!; wait \"$child\"; child=; sleep 1; done",
    ]
    .join("; ");
    let mut shell_args = vec![
        "-c".into(),
        launcher,
        "cubiclantern-pinggy".into(),
        pid_file.to_string_lossy().into_owned(),
        program.to_string_lossy().into_owned(),
    ];
    shell_args.extend(args.iter().cloned());
    shell_args
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::pinggy_shell_args;
    use std::path::Path;
    use std::process::{Command, Stdio};
    use std::thread;
    use std::time::{Duration, Instant};

    #[test]
    fn stopping_pinggy_launcher_stops_its_tunnel_child() {
        let suffix = uuid::Uuid::new_v4();
        let pid_file = std::env::temp_dir().join(format!("cubiclantern-test-{suffix}.pid"));
        let child_pid_file = std::env::temp_dir().join(format!("cubiclantern-test-{suffix}.child"));
        let tunnel_args = vec![
            "-c".into(),
            "echo $$ > \"$1\"; exec sleep 30".into(),
            "pinggy-test".into(),
            child_pid_file.to_string_lossy().into_owned(),
        ];
        let mut launcher = Command::new("sh")
            .args(pinggy_shell_args(Path::new("sh"), &tunnel_args, &pid_file))
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("start Pinggy shell wrapper");

        let deadline = Instant::now() + Duration::from_secs(5);
        while (!pid_file.exists() || !child_pid_file.exists()) && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(50));
        }
        assert!(pid_file.exists(), "wrapper should publish its pid");
        assert!(child_pid_file.exists(), "tunnel child should start");
        let child_pid = std::fs::read_to_string(&child_pid_file)
            .expect("read tunnel child pid")
            .trim()
            .to_owned();
        let launcher_pid = std::fs::read_to_string(&pid_file)
            .expect("read launcher pid")
            .trim()
            .to_owned();

        let status = Command::new("kill")
            .args(["-TERM", &launcher_pid])
            .status()
            .expect("signal Pinggy wrapper");
        assert!(status.success(), "wrapper should accept termination");
        let status = launcher.wait().expect("wait for Pinggy wrapper");
        assert!(status.success(), "wrapper should exit cleanly");
        assert!(!pid_file.exists(), "wrapper should remove its pid file");

        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            let still_running = Command::new("kill")
                .args(["-0", &child_pid])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .expect("check tunnel child");
            if !still_running.success() || Instant::now() >= deadline {
                assert!(!still_running.success(), "tunnel child should be stopped");
                break;
            }
            thread::sleep(Duration::from_millis(50));
        }
        let _ = std::fs::remove_file(child_pid_file);
    }
}
