use crate::config::AppPaths;
use crate::downloads::download_java;
use crate::metadata::{ServerMeta, ServerType};
use crate::versions::numeric_parts;
use regex::Regex;
use serde_json::Value;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

pub struct ServerProcess {
    pub meta: ServerMeta,
    pub lines: Vec<String>,
    child: Option<Child>,
    stdin: Option<ChildStdin>,
    output: Receiver<String>,
    output_tx: mpsc::Sender<String>,
    stop_deadline: Option<Instant>,
    restart_after_stop: bool,
    players_online: Vec<String>,
    java_busy: bool,
    playit: Option<Child>,
    playit_status: String,
    playit_reauth_required: bool,
    pinggy: Vec<Child>,
    pinggy_pid_files: Vec<Option<PathBuf>>,
    pinggy_active: bool,
    pinggy_deadline: Option<Instant>,
    pinggy_warn_10: bool,
    pinggy_warn_5: bool,
    backup_deadline: Option<Instant>,
    backup_busy: bool,
}

impl ServerProcess {
    pub fn load(path: impl AsRef<Path>) -> Result<Self, String> {
        let meta = ServerMeta::load(path)?;
        let (output_tx, output) = mpsc::channel();
        Ok(Self {
            meta,
            lines: Vec::new(),
            child: None,
            stdin: None,
            output,
            output_tx,
            stop_deadline: None,
            restart_after_stop: false,
            players_online: Vec::new(),
            java_busy: false,
            playit: None,
            playit_status: String::new(),
            playit_reauth_required: false,
            pinggy: Vec::new(),
            pinggy_pid_files: Vec::new(),
            pinggy_active: false,
            pinggy_deadline: None,
            pinggy_warn_10: false,
            pinggy_warn_5: false,
            backup_deadline: None,
            backup_busy: false,
        })
    }

    pub fn is_running(&mut self) -> bool {
        if let Some(child) = self.child.as_mut() {
            matches!(child.try_wait(), Ok(None))
        } else {
            false
        }
    }

    pub fn start(&mut self, paths: &AppPaths) -> Result<(), String> {
        if self.is_running() || self.java_busy {
            return Ok(());
        }
        self.meta = ServerMeta::load(&self.meta.path)?;
        let kind = self
            .meta
            .kind()
            .ok_or_else(|| "Unknown server type.".to_owned())?;
        if kind.java() {
            let major = self
                .meta
                .value
                .get("java")
                .and_then(Value::as_u64)
                .unwrap_or(17) as u32;
            self.java_busy = true;
            let java = download_java(paths, major);
            self.java_busy = false;
            java?;
        }
        let (program, args) = self.command(paths)?;
        let mut command = Command::new(program);
        command
            .args(args)
            .current_dir(&self.meta.path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000);
        }
        let mut child = command
            .spawn()
            .map_err(|e| format!("Starting server process: {e}"))?;
        self.stdin = child.stdin.take();
        if let Some(stdout) = child.stdout.take() {
            let sender = self.output_tx.clone();
            thread::spawn(move || {
                for line in BufReader::new(stdout).lines() {
                    match line {
                        Ok(line) => {
                            if sender.send(line).is_err() {
                                break;
                            }
                        }
                        Err(_) => break,
                    }
                }
            });
        }
        if let Some(stderr) = child.stderr.take() {
            let sender = self.output_tx.clone();
            thread::spawn(move || {
                for line in BufReader::new(stderr).lines() {
                    match line {
                        Ok(line) => {
                            if sender.send(line).is_err() {
                                break;
                            }
                        }
                        Err(_) => break,
                    }
                }
            });
        }
        self.child = Some(child);
        self.stop_deadline = None;
        self.restart_after_stop = false;
        self.players_online.clear();
        self.log("Starting server...");
        let backup = self.meta.value.get("backup").cloned().unwrap_or_default();
        let interval = backup
            .get("intervallum")
            .and_then(Value::as_u64)
            .unwrap_or(30);
        self.backup_deadline = (interval > 0)
            .then(|| Instant::now() + Duration::from_secs(interval.saturating_mul(60)));
        if backup
            .get("engedelyezve")
            .and_then(Value::as_bool)
            .unwrap_or(true)
            && backup
                .get("indulaskor")
                .and_then(Value::as_bool)
                .unwrap_or(true)
        {
            self.backup_busy = true;
            let server_path = self.meta.path.clone();
            let meta = self.meta.clone();
            let sender = self.output_tx.clone();
            thread::spawn(move || {
                let message = match crate::backup::create_backup(&server_path, &meta) {
                    Ok(path) => format!("Automatic backup saved: {}", path.display()),
                    Err(error) => format!("Automatic backup failed: {error}"),
                };
                let _ = sender.send(message);
            });
        }
        Ok(())
    }

    fn command(&self, paths: &AppPaths) -> Result<(PathBuf, Vec<String>), String> {
        let kind = self
            .meta
            .kind()
            .ok_or_else(|| "Unknown server type.".to_owned())?;
        if kind == ServerType::Bedrock {
            let executable = if cfg!(windows) {
                "bedrock_server.exe"
            } else {
                "bedrock_server"
            };
            return Ok((self.meta.path.join(executable), Vec::new()));
        }
        if kind == ServerType::Pumpkin {
            let file = self
                .meta
                .value
                .get("fajl")
                .and_then(Value::as_str)
                .filter(|name| !name.is_empty())
                .ok_or_else(|| "PumpkinMC binary is not configured.".to_owned())?;
            return Ok((self.meta.path.join(file), Vec::new()));
        }
        let java_major = self
            .meta
            .value
            .get("java")
            .and_then(Value::as_u64)
            .unwrap_or(17) as u32;
        let java = crate::downloads::java_path(paths, java_major)
            .ok_or_else(|| format!("The managed Java {java_major} runtime is not installed."))?;
        let ram = self
            .meta
            .value
            .get("ram")
            .and_then(Value::as_u64)
            .unwrap_or(2048);
        let memory = [format!("-Xms{ram}M"), format!("-Xmx{ram}M")];
        if matches!(kind, ServerType::Forge | ServerType::Neoforge) {
            if let Some(args_file) = self.arguments_file(kind) {
                fs::write(
                    self.meta.path.join("user_jvm_args.txt"),
                    format!("{}\n", memory.join("\n")),
                )
                .map_err(|e| format!("Writing JVM arguments: {e}"))?;
                return Ok((
                    java,
                    vec![
                        "@user_jvm_args.txt".into(),
                        format!("@{}", args_file),
                        "nogui".into(),
                    ],
                ));
            }
            if let Some(jar) = self.forge_jar() {
                let mut args = memory.to_vec();
                args.extend(["-jar".into(), jar, "nogui".into()]);
                return Ok((java, args));
            }
            return Err("Forge server launcher arguments were not found.".into());
        }
        let jar = self
            .meta
            .value
            .get("fajl")
            .and_then(Value::as_str)
            .filter(|file| !file.is_empty())
            .ok_or_else(|| "Server JAR filename is not configured.".to_owned())?;
        let mut args = memory.to_vec();
        args.extend(["-jar".into(), jar.into(), "nogui".into()]);
        Ok((java, args))
    }

    fn arguments_file(&self, kind: ServerType) -> Option<String> {
        let directory = match kind {
            ServerType::Forge => self.meta.path.join("libraries/net/minecraftforge/forge"),
            ServerType::Neoforge => self.meta.path.join("libraries/net/neoforged/neoforge"),
            _ => return None,
        };
        let filename = if cfg!(windows) {
            "win_args.txt"
        } else {
            "unix_args.txt"
        };
        let expected = self
            .meta
            .value
            .get("jar_loader_version")
            .and_then(Value::as_str)
            .filter(|version| {
                version
                    .chars()
                    .all(|ch| ch.is_ascii_alphanumeric() || "._-".contains(ch))
            });
        let entries = fs::read_dir(directory).ok()?;
        let mut candidates = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path().join(filename);
            if path.is_file() {
                let version = path.parent()?.file_name()?.to_string_lossy().into_owned();
                candidates.push((version, path));
            }
        }
        if let Some(expected) = expected
            && let Some((_, path)) = candidates.iter().find(|(version, _)| version == expected)
        {
            return path
                .strip_prefix(&self.meta.path)
                .ok()
                .map(|path| path.to_string_lossy().replace('\\', "/"));
        }
        candidates.sort_by(|a, b| numeric_parts(&b.0).cmp(&numeric_parts(&a.0)));
        candidates
            .first()
            .and_then(|(_, path)| path.strip_prefix(&self.meta.path).ok())
            .map(|path| path.to_string_lossy().replace('\\', "/"))
    }

    fn forge_jar(&self) -> Option<String> {
        let mut jars = fs::read_dir(&self.meta.path)
            .ok()?
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| {
                        name.starts_with("forge-")
                            && name.ends_with(".jar")
                            && !name.contains("installer")
                    })
            })
            .collect::<Vec<_>>();
        jars.sort();
        jars.first().and_then(|path| {
            path.file_name()
                .map(|name| name.to_string_lossy().into_owned())
        })
    }

    pub fn send_command(&mut self, command: &str) -> Result<(), String> {
        if !self.is_running() {
            return Err("The server is not running.".into());
        }
        self.log(&format!("> {command}"));
        if let Some(stdin) = self.stdin.as_mut() {
            writeln!(stdin, "{command}").map_err(|e| format!("Sending server command: {e}"))?;
            stdin
                .flush()
                .map_err(|e| format!("Flushing server command: {e}"))?;
        }
        Ok(())
    }

    pub fn stop(&mut self) -> Result<(), String> {
        if !self.is_running() {
            return Ok(());
        }
        self.restart_after_stop = false;
        self.send_command("stop")?;
        self.stop_deadline = Some(
            Instant::now()
                + if self.meta.kind() == Some(ServerType::Pumpkin) {
                    Duration::from_secs(15)
                } else {
                    Duration::from_secs(45)
                },
        );
        Ok(())
    }

    pub fn restart(&mut self) -> Result<(), String> {
        if self.is_running() {
            self.restart_after_stop = true;
            self.stop()?;
            self.restart_after_stop = true;
            Ok(())
        } else {
            Err("The server is not running.".into())
        }
    }

    pub fn force_stop(&mut self) -> Result<(), String> {
        if let Some(child) = self.child.as_mut() {
            child
                .kill()
                .map_err(|e| format!("Stopping server process: {e}"))?;
            self.stop_deadline = None;
        }
        Ok(())
    }

    pub fn poll(&mut self, paths: &AppPaths) -> Result<Vec<String>, String> {
        let mut output = Vec::new();
        loop {
            match self.output.try_recv() {
                Ok(line) => {
                    if let Some(line) = self.process_line(line) {
                        output.push(line);
                    }
                }
                Err(TryRecvError::Empty | TryRecvError::Disconnected) => break,
            }
        }
        if self
            .stop_deadline
            .is_some_and(|deadline| Instant::now() >= deadline)
            && self.is_running()
        {
            self.force_stop()?;
        }
        if let Some(child) = self.child.as_mut()
            && let Some(status) = child
                .try_wait()
                .map_err(|e| format!("Checking server process: {e}"))?
        {
            self.child = None;
            self.stdin = None;
            self.stop_deadline = None;
            self.log(&format!(
                "Server stopped (exit code {}).",
                status.code().unwrap_or(-1)
            ));
            let restart = std::mem::take(&mut self.restart_after_stop);
            if restart {
                self.start(paths)?;
            }
        }
        self.poll_tunnels(paths)?;
        self.poll_backup()?;
        Ok(output)
    }

    fn poll_backup(&mut self) -> Result<(), String> {
        if !self.is_running() || self.backup_busy {
            return Ok(());
        }
        let backup = self.meta.value.get("backup").cloned().unwrap_or_default();
        let enabled = backup
            .get("engedelyezve")
            .and_then(Value::as_bool)
            .unwrap_or(true);
        let interval = backup
            .get("intervallum")
            .and_then(Value::as_u64)
            .unwrap_or(30);
        if !enabled
            || interval == 0
            || !self
                .backup_deadline
                .is_some_and(|deadline| Instant::now() >= deadline)
        {
            return Ok(());
        }
        self.backup_busy = true;
        self.backup_deadline =
            Some(Instant::now() + Duration::from_secs(interval.saturating_mul(60)));
        let server_path = self.meta.path.clone();
        let meta = self.meta.clone();
        let sender = self.output_tx.clone();
        thread::spawn(move || {
            let message = match crate::backup::create_backup(&server_path, &meta) {
                Ok(path) => format!("Automatic backup saved: {}", path.display()),
                Err(error) => format!("Automatic backup failed: {error}"),
            };
            let _ = sender.send(message);
        });
        Ok(())
    }

    pub fn playit_running(&mut self) -> bool {
        if let Some(child) = self.playit.as_mut() {
            if matches!(child.try_wait(), Ok(None)) {
                return true;
            }
            self.playit = None;
            self.playit_status = "Stopped".into();
        }
        false
    }

    pub fn playit_status(&self) -> &str {
        &self.playit_status
    }

    pub fn take_playit_reauth_required(&mut self) -> bool {
        std::mem::take(&mut self.playit_reauth_required)
    }

    pub fn start_playit(&mut self, paths: &AppPaths) -> Result<(), String> {
        if self.playit_running() {
            return Ok(());
        }
        let secret = crate::tunnels::playit_secret_path(paths, &self.meta.path)?;
        if !secret.is_file() {
            return Err("Link a Playit account before starting the agent.".into());
        }
        let binary = crate::tunnels::playit_binary(paths)?;
        let socket = if cfg!(windows) {
            let id = self
                .meta
                .path
                .to_string_lossy()
                .replace(['\\', '/', ':'], "_");
            format!(r"\\.\pipe\CubicLantern-{id}")
        } else {
            std::env::temp_dir()
                .join(format!(
                    "CubicLantern-{}.sock",
                    crate::tunnels::playit_secret_path(paths, &self.meta.path)?
                        .file_stem()
                        .unwrap_or_default()
                        .to_string_lossy()
                ))
                .to_string_lossy()
                .into_owned()
        };
        let mut command = Command::new(&binary);
        command
            .arg("--secret-path")
            .arg(secret)
            .arg("--socket-path")
            .arg(socket)
            .current_dir(&paths.playit)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x00000010);
        }
        let mut child = command
            .spawn()
            .map_err(|error| format!("Starting Playit agent: {error}"))?;
        if let Some(stdout) = child.stdout.take() {
            let tx = self.output_tx.clone();
            thread::spawn(move || {
                for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                    if tx.send(line).is_err() {
                        break;
                    }
                }
            });
        }
        if let Some(stderr) = child.stderr.take() {
            let tx = self.output_tx.clone();
            thread::spawn(move || {
                for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                    if tx.send(line).is_err() {
                        break;
                    }
                }
            });
        }
        self.playit = Some(child);
        self.playit_status = "Running".into();
        self.log("Playit agent started.");
        Ok(())
    }

    pub fn stop_playit(&mut self) -> Result<(), String> {
        if let Some(mut child) = self.playit.take()
            && matches!(child.try_wait(), Ok(None))
        {
            child
                .kill()
                .map_err(|error| format!("Stopping Playit agent: {error}"))?;
        }
        self.playit_status = "Stopped".into();
        self.log("Playit agent stopped.");
        Ok(())
    }

    pub fn pinggy_running(&mut self) -> bool {
        if self.pinggy.is_empty() {
            return false;
        }
        self.pinggy
            .iter_mut()
            .all(|child| matches!(child.try_wait(), Ok(None)))
    }

    pub fn pinggy_active(&self) -> bool {
        self.pinggy_active
    }

    pub fn start_pinggy(&mut self, paths: &AppPaths, manual: bool) -> Result<(), String> {
        self.stop_pinggy(false)?;
        self.pinggy_active = false;
        self.pinggy_deadline = None;
        let tunnels = self
            .meta
            .value
            .get("pinggy")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let enabled = tunnels
            .into_iter()
            .filter(|tunnel| tunnel.get("engedelyezve").and_then(Value::as_bool) == Some(true))
            .collect::<Vec<_>>();
        if enabled.is_empty() {
            self.pinggy_active = false;
            self.log("No Pinggy tunnels are enabled.");
            return Ok(());
        }
        if manual {
            let _ = self.send_command("say Pinggy tunnel restarting.");
        }
        let mut children = Vec::new();
        let mut pid_files = Vec::new();
        for (index, tunnel) in enabled.iter().enumerate() {
            let (program, args) = match crate::tunnels::pinggy_command(paths, tunnel) {
                Ok(command) => command,
                Err(error) => {
                    stop_pinggy_processes(&mut children, &mut pid_files)?;
                    return Err(error);
                }
            };
            let title = format!("Pinggy {} - {}", index + 1, self.meta.name());
            let (terminal, terminal_args, pid_file) =
                match crate::tunnels::terminal_command(&program, &args, &self.meta.path, &title) {
                    Ok(command) => command,
                    Err(error) => {
                        stop_pinggy_processes(&mut children, &mut pid_files)?;
                        return Err(error);
                    }
                };
            let mut command = Command::new(terminal);
            command.args(terminal_args).current_dir(&self.meta.path);
            #[cfg(target_os = "windows")]
            {
                use std::os::windows::process::CommandExt;
                command.creation_flags(0x00000010);
            }
            match command.spawn() {
                Ok(child) => {
                    children.push(child);
                    pid_files.push(pid_file);
                }
                Err(error) => {
                    if let Some(pid_file) = pid_file {
                        let _ = fs::remove_file(pid_file);
                    }
                    stop_pinggy_processes(&mut children, &mut pid_files)?;
                    self.pinggy_active = false;
                    return Err(format!("Starting Pinggy tunnel: {error}"));
                }
            }
        }
        self.pinggy = children;
        self.pinggy_pid_files = pid_files;
        self.pinggy_active = true;
        self.pinggy_deadline = Some(Instant::now() + Duration::from_secs(3600));
        self.pinggy_warn_10 = false;
        self.pinggy_warn_5 = false;
        let message = if manual {
            "Pinggy restarted."
        } else {
            "Pinggy started."
        };
        self.pinggy_notice(message);
        self.log(if manual {
            "Pinggy tunnels restarted."
        } else {
            "Pinggy tunnels started."
        });
        let _ = paths;
        Ok(())
    }

    pub fn stop_pinggy(&mut self, manual: bool) -> Result<(), String> {
        if manual {
            self.pinggy_active = false;
        }
        stop_pinggy_processes(&mut self.pinggy, &mut self.pinggy_pid_files)?;
        if manual {
            self.pinggy_deadline = None;
            self.pinggy_notice("Pinggy stopped.");
            self.log("Pinggy tunnels stopped.");
        }
        Ok(())
    }

    pub fn restart_pinggy(&mut self, paths: &AppPaths) -> Result<(), String> {
        self.pinggy_active = true;
        self.pinggy_notice("Pinggy is restarting.");
        self.stop_pinggy(false)?;
        std::thread::sleep(Duration::from_millis(1500));
        self.start_pinggy(paths, true)
    }

    fn poll_tunnels(&mut self, paths: &AppPaths) -> Result<(), String> {
        self.playit_running();
        if let Some(deadline) = self.pinggy_deadline {
            let remaining = deadline.saturating_duration_since(Instant::now());
            let notices = self
                .meta
                .value
                .get("pinggyertesites")
                .and_then(Value::as_bool)
                .unwrap_or(true);
            if notices && remaining <= Duration::from_secs(600) && !self.pinggy_warn_10 {
                let _ = self.send_command("say Pinggy tunnels expire in 10 minutes.");
                self.pinggy_warn_10 = true;
            }
            if notices && remaining <= Duration::from_secs(300) && !self.pinggy_warn_5 {
                let _ = self.send_command("say Pinggy tunnels expire in 5 minutes.");
                self.pinggy_warn_5 = true;
            }
            if remaining.is_zero() {
                self.restart_pinggy(paths)?;
            }
        }
        if self.pinggy_active && !self.pinggy_running() {
            self.pinggy_notice("Pinggy tunnel stopped and is restarting.");
            self.start_pinggy(paths, true)?;
        }
        Ok(())
    }

    fn pinggy_notice(&mut self, message: &str) {
        if self
            .meta
            .value
            .get("pinggyertesites")
            .and_then(Value::as_bool)
            .unwrap_or(true)
        {
            let _ = self.send_command(&format!("say {message}"));
        }
    }

    fn process_line(&mut self, line: String) -> Option<String> {
        if line
            .to_ascii_lowercase()
            .contains("configured agent secret is no longer valid")
        {
            self.playit_reauth_required = true;
        }
        if line.starts_with("Automatic backup saved:")
            || line.starts_with("Automatic backup failed:")
        {
            self.backup_busy = false;
            let interval = self
                .meta
                .value
                .pointer("/backup/intervallum")
                .and_then(Value::as_u64)
                .unwrap_or(30);
            self.backup_deadline = (interval > 0)
                .then(|| Instant::now() + Duration::from_secs(interval.saturating_mul(60)));
        }
        static ANSI: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
        static JOIN: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
        static LEAVE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
        let line = ANSI
            .get_or_init(|| Regex::new(r"\x1b\[[0-9;?]*[ -/]*[@-~]").unwrap())
            .replace_all(&line, "")
            .trim_end_matches('\r')
            .to_owned();
        if line.trim().is_empty() {
            return None;
        }
        self.log(&line);
        static CLAIM: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
        static ADDRESS: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
        if let Some(claim) = CLAIM
            .get_or_init(|| Regex::new(r"https://playit\.gg/claim/[A-Za-z0-9_-]+").unwrap())
            .find(&line)
        {
            self.playit_status = format!("Claim this agent: {}", claim.as_str());
        }
        if let Some(address) = ADDRESS
            .get_or_init(|| {
                Regex::new(
                    r"\b([a-z0-9][a-z0-9.-]*\.(?:ply\.gg|joinmc\.link|playit\.plus)(?::\d+)?)",
                )
                .unwrap()
            })
            .captures(&line)
            .and_then(|capture| capture.get(1))
        {
            let address = address.as_str().to_ascii_lowercase();
            if !address.starts_with("playit.") && !address.starts_with("www.") {
                self.meta.set("playitcim", Value::String(address));
                let _ = self.meta.save();
                self.playit_status = "Running".into();
            }
        }
        let joined = JOIN.get_or_init(|| {
            Regex::new(r"\]: (?:\[Not Secure\] )?(\w{1,16}) joined the game\s*$|Player connected: ([^,\r\n]+),").unwrap()
        });
        if let Some(capture) = joined.captures(&line) {
            let player = capture
                .get(1)
                .or_else(|| capture.get(2))
                .map(|m| m.as_str().trim())
                .unwrap_or("");
            if !player.is_empty() {
                if !self.players_online.iter().any(|known| known == player) {
                    self.players_online.push(player.to_owned());
                }

                if let Some(players) = self
                    .meta
                    .value
                    .get_mut("jatekosok")
                    .and_then(Value::as_array_mut)
                    && !players.iter().any(|known| known.as_str() == Some(player))
                {
                    players.push(Value::String(player.to_owned()));
                    let _ = self.meta.save();
                }
            }
            return Some(line);
        }
        let left = LEAVE.get_or_init(|| {
            Regex::new(r"\]: (\w{1,16}) left the game\s*$|Player disconnected: ([^,\r\n]+),")
                .unwrap()
        });
        if let Some(capture) = left.captures(&line) {
            let player = capture
                .get(1)
                .or_else(|| capture.get(2))
                .map(|m| m.as_str().trim())
                .unwrap_or("");
            self.players_online.retain(|known| known != player);
        }
        Some(line)
    }

    pub fn online_players(&self) -> &[String] {
        &self.players_online
    }

    pub fn log(&mut self, line: &str) {
        self.lines.push(line.to_owned());
        if self.lines.len() > 5000 {
            self.lines.drain(0..1000);
        }
    }

    pub fn memory_mib(&mut self) -> u64 {
        let Some(child) = self.child.as_ref() else {
            return 0;
        };
        use sysinfo::{Pid, ProcessRefreshKind, RefreshKind, System};
        let pid = Pid::from_u32(child.id());
        let mut system = System::new_with_specifics(
            RefreshKind::nothing().with_processes(ProcessRefreshKind::everything()),
        );
        system.refresh_processes(sysinfo::ProcessesToUpdate::Some(&[pid]), true);
        system
            .process(pid)
            .map(|process| process.memory() / (1024 * 1024))
            .unwrap_or(0)
    }
}

impl Drop for ServerProcess {
    fn drop(&mut self) {
        if let Some(child) = self.child.as_mut() {
            let _ = child.kill();
        }
        if let Some(child) = self.playit.as_mut() {
            let _ = child.kill();
        }
        let _ = stop_pinggy_processes(&mut self.pinggy, &mut self.pinggy_pid_files);
    }
}

fn stop_pinggy_processes(
    children: &mut Vec<Child>,
    pid_files: &mut Vec<Option<PathBuf>>,
) -> Result<(), String> {
    let mut first_error = None;
    for (mut child, pid_file) in children.drain(..).zip(pid_files.drain(..)) {
        if matches!(child.try_wait(), Ok(None)) {
            #[cfg(target_os = "linux")]
            if let Some(pid_file) = pid_file.as_deref() {
                stop_linux_pinggy_shell(pid_file);
            }
            #[cfg(target_os = "windows")]
            {
                let _ = Command::new("taskkill")
                    .args(["/PID", &child.id().to_string(), "/T", "/F"])
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
            }
            for _ in 0..30 {
                match child.try_wait() {
                    Ok(Some(_)) => break,
                    Ok(None) => thread::sleep(Duration::from_millis(100)),
                    Err(error) => {
                        first_error.get_or_insert_with(|| {
                            format!("Checking Pinggy tunnel process: {error}")
                        });
                        break;
                    }
                }
            }
            if matches!(child.try_wait(), Ok(None)) {
                if let Err(error) = child.kill() {
                    first_error.get_or_insert_with(|| format!("Stopping Pinggy tunnel: {error}"));
                }
            }
            if let Err(error) = child.wait() {
                first_error.get_or_insert_with(|| format!("Waiting for Pinggy tunnel: {error}"));
            }
        }
        if let Some(pid_file) = pid_file {
            let _ = fs::remove_file(pid_file);
        }
    }
    if let Some(error) = first_error {
        Err(error)
    } else {
        Ok(())
    }
}

#[cfg(target_os = "linux")]
fn stop_linux_pinggy_shell(pid_file: &Path) {
    use std::os::unix::ffi::OsStrExt;

    let marker = pid_file.as_os_str().as_bytes();
    for _ in 0..20 {
        if let Ok(pid) = fs::read_to_string(pid_file).and_then(|pid| {
            pid.trim()
                .parse::<u32>()
                .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))
        }) {
            let cmdline = fs::read(format!("/proc/{pid}/cmdline")).unwrap_or_default();
            if cmdline.windows(marker.len()).any(|window| window == marker) {
                let _ = Command::new("kill")
                    .args(["-TERM", &pid.to_string()])
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
                return;
            }
        }
        thread::sleep(Duration::from_millis(100));
    }
}
