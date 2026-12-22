use crate::i18n;
use crate::screens;
use cubiclantern_core::backup;
use cubiclantern_core::config::AppPaths;
use cubiclantern_core::create::{self, CreateRequest};
use cubiclantern_core::metadata::{ServerMeta, ServerType};
use cubiclantern_core::process::ServerProcess;
use cubiclantern_core::{downloads, players, properties, versions};
use eframe::egui::{self, Color32, RichText};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::thread;
use std::time::Duration;
use tray_icon::{
    Icon, TrayIcon,
    menu::{Menu, MenuEvent, MenuItem},
};
use tray_icon::{TrayIconBuilder, TrayIconEvent};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Page {
    Control,
    World,
    Players,
    Backups,
    Mods,
    Plugins,
    Settings,
}

impl Page {
    fn key(self) -> &'static str {
        match self {
            Self::Control => "menu_iranyitas",
            Self::World => "menu_vilag",
            Self::Players => "menu_jatekosok",
            Self::Backups => "backup_cim",
            Self::Mods => "menu_modok",
            Self::Plugins => "menu_pluginek",
            Self::Settings => "menu_beallitasok",
        }
    }
}

pub(super) enum WorkerResult {
    Versions(ServerType, Result<Vec<String>, String>),
    TransferVersions(ServerType, Result<Vec<String>, String>),
    CreateProgress(String, i32),
    Created(Result<PathBuf, String>),
    Updated(PathBuf, Result<Option<String>, String>),
    UpdateAvailable(usize, Result<Option<String>, String>),
    JavaPrepared(u32, Result<PathBuf, String>),
    Backup(usize, Result<PathBuf, String>),
    JavaDeleted(Result<(), String>),
    AppUpdate(Result<Option<String>, String>),
    PlayerUuid(usize, String, Result<String, String>),
    PlayerDataDeleted(Result<usize, String>),
    PlayitClaimed(usize, Result<String, String>),
    PlayitDownloaded(usize, Result<(), String>),
}

pub(super) enum PendingWorldImport {
    Directory(PathBuf),
    Zip(PathBuf),
}

pub struct DesktopApp {
    pub(super) paths: Option<AppPaths>,
    pub(super) startup_error: Option<String>,
    pub(super) servers: Vec<ServerProcess>,
    pub(super) selected: Option<usize>,
    application_settings_open: bool,
    pub(super) page: Page,
    pub(super) language: String,
    pub(super) sender: Sender<WorkerResult>,
    pub(super) receiver: Receiver<WorkerResult>,
    pub(super) status: String,
    pub(super) error: Option<String>,
    pub(super) create_open: bool,
    pub(super) create_name: String,
    pub(super) create_kind: ServerType,
    pub(super) create_versions: Vec<String>,
    pub(super) create_version: String,
    pub(super) create_eula: bool,
    pub(super) create_ram: u64,
    pub(super) create_properties: BTreeMap<String, String>,
    pub(super) version_loading: bool,
    pub(super) create_loading: bool,
    pub(super) progress: i32,
    pub(super) task_text: String,
    pub(super) command_input: String,
    pub(super) player_input: String,
    pub(super) playit_address_edit: String,
    pub(super) pumpkin_config: String,
    pub(super) backup_enabled: bool,
    pub(super) backup_start: bool,
    pub(super) backup_interval: u64,
    pub(super) backup_keep: u64,
    pub(super) backup_tag: String,
    pub(super) backup_path: String,
    pub(super) app_update_checking: bool,
    java_starting: HashMap<u32, Vec<PathBuf>>,
    update_installing: HashSet<PathBuf>,
    pub(super) transfer_versions: Vec<String>,
    pub(super) transfer_version: String,
    pub(super) transfer_loading: bool,
    pub(super) transfer_confirmation: Option<(usize, String)>,
    pub(super) transfer_source: Option<PathBuf>,
    pub(super) properties_map: BTreeMap<String, String>,
    pub(super) property_edits: BTreeMap<String, String>,
    pub(super) server_name_edit: String,
    pub(super) ram_edit: String,
    pub(super) java_edit: String,
    pub(super) world_seed: String,
    pub(super) property_key_edit: String,
    pub(super) property_value_edit: String,
    pub(super) selected_player: String,
    pub(super) mod_delete_confirmation: Option<PathBuf>,
    pub(super) player_delete_confirmation: Option<(usize, String)>,
    pub(super) world_reset_confirmation: Option<usize>,
    pub(super) world_import_confirmation: Option<(usize, PendingWorldImport)>,
    pub(super) force_stop_confirmation: Option<usize>,
    pub(super) app_update_confirmation: Option<String>,
    pub(super) java_delete_confirmation: bool,
    close_confirmation: bool,
    exit_after_stop: bool,
    tray_exit_requested: bool,
    minimize_to_tray: bool,
    tray_icon: Option<TrayIcon>,
    pub(super) delete_confirmation: bool,
    pub(super) playit_pending: Option<usize>,
    pub(super) playit_claim_url: String,
    pub(super) update_confirmation: Option<(usize, String)>,
    pub(super) update_checking: bool,
    last_opened_server: Option<PathBuf>,
}

impl DesktopApp {
    pub(super) fn new() -> Self {
        let (sender, receiver) = mpsc::channel();
        let paths_result = AppPaths::discover();
        let (paths, startup_error) = match paths_result {
            Ok(paths) => (Some(paths), None),
            Err(error) => (None, Some(error)),
        };
        let mut app = Self {
            paths,
            startup_error,
            servers: Vec::new(),
            selected: None,
            application_settings_open: false,
            page: Page::Control,
            language: "en".into(),
            sender,
            receiver,
            status: String::new(),
            error: None,
            create_open: false,
            create_name: String::new(),
            create_kind: ServerType::Vanilla,
            create_versions: Vec::new(),
            create_version: String::new(),
            create_eula: false,
            create_ram: 2048,
            create_properties: default_properties(ServerType::Vanilla),
            version_loading: false,
            create_loading: false,
            progress: 0,
            task_text: String::new(),
            command_input: String::new(),
            player_input: String::new(),
            playit_address_edit: String::new(),
            pumpkin_config: String::new(),
            backup_enabled: true,
            backup_start: true,
            backup_interval: 30,
            backup_keep: 10,
            backup_tag: "backup".into(),
            backup_path: String::new(),
            app_update_checking: false,
            java_starting: HashMap::new(),
            update_installing: HashSet::new(),
            transfer_versions: Vec::new(),
            transfer_version: String::new(),
            transfer_loading: false,
            transfer_confirmation: None,
            transfer_source: None,
            properties_map: BTreeMap::new(),
            property_edits: BTreeMap::new(),
            server_name_edit: String::new(),
            ram_edit: String::new(),
            java_edit: String::new(),
            world_seed: String::new(),
            property_key_edit: String::new(),
            property_value_edit: String::new(),
            selected_player: String::new(),
            mod_delete_confirmation: None,
            player_delete_confirmation: None,
            world_reset_confirmation: None,
            world_import_confirmation: None,
            force_stop_confirmation: None,
            app_update_confirmation: None,
            java_delete_confirmation: false,
            close_confirmation: false,
            exit_after_stop: false,
            tray_exit_requested: false,
            minimize_to_tray: false,
            tray_icon: None,
            delete_confirmation: false,
            playit_pending: None,
            playit_claim_url: String::new(),
            update_confirmation: None,
            update_checking: false,
            last_opened_server: None,
        };
        if let Some(paths) = &app.paths {
            let (language, preferences) = app.load_preferences(paths);
            app.language = language;
            app.minimize_to_tray = preferences
                .get("talca")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            app.reload_servers();
            app.check_app_update();
        }
        app
    }

    fn refresh_tray(&mut self, context: &egui::Context) {
        if !self.minimize_to_tray {
            self.tray_icon = None;
            return;
        }
        if self.tray_icon.is_none() {
            let result = (|| {
                let menu = Menu::new();
                let exit = MenuItem::new(self.t("kilepes"), true, None);
                menu.append(&exit).map_err(|error| error.to_string())?;
                let mut rgba = vec![0_u8; 32 * 32 * 4];
                for pixel in rgba.chunks_exact_mut(4) {
                    pixel.copy_from_slice(&[39, 103, 133, 255]);
                }
                let icon = Icon::from_rgba(rgba, 32, 32).map_err(|error| error.to_string())?;
                TrayIconBuilder::new()
                    .with_tooltip("CubicLantern")
                    .with_menu(Box::new(menu))
                    .with_icon(icon)
                    .build()
                    .map_err(|error| error.to_string())
            })();
            match result {
                Ok(icon) => self.tray_icon = Some(icon),
                Err(error) => {
                    self.minimize_to_tray = false;
                    self.tray_icon = None;
                    if let Err(save_error) = self.save_preference("talca", Value::Bool(false)) {
                        self.error = Some(format!("{error}; {save_error}"));
                    } else {
                        self.error = Some(error);
                    }
                }
            }
        }
        if self.tray_icon.is_some() {
            context.request_repaint_after(Duration::from_millis(250));
            while TrayIconEvent::receiver().try_recv().is_ok() {
                context.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                context.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            }
            if MenuEvent::receiver().try_recv().is_ok() {
                self.tray_exit_requested = true;
                context.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                context.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                context.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    fn load_preferences(&self, paths: &AppPaths) -> (String, Value) {
        let config = fs::read_to_string(&paths.config)
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .unwrap_or_else(|| json!({}));
        let language = config
            .get("nyelv")
            .and_then(Value::as_str)
            .filter(|language| matches!(*language, "en" | "hu"))
            .unwrap_or("en")
            .to_owned();
        (language, config)
    }

    fn save_preference(&self, key: &str, value: Value) -> Result<(), String> {
        let paths = self
            .paths
            .as_ref()
            .ok_or("Application data directory is unavailable.")?;
        let (_, mut config) = self.load_preferences(paths);
        config[key] = value;
        fs::write(
            &paths.config,
            serde_json::to_vec_pretty(&config).map_err(|e| e.to_string())?,
        )
        .map_err(|e| format!("Saving application settings: {e}"))
    }

    pub(super) fn t(&self, key: &str) -> String {
        i18n::text(&self.language, key)
    }

    pub(super) fn reload_servers(&mut self) {
        let Some(paths) = &self.paths else {
            return;
        };
        match paths.servers_in() {
            Ok(directories) => {
                let mut servers = Vec::new();
                for directory in directories {
                    match ServerProcess::load(&directory) {
                        Ok(server) => servers.push(server),
                        Err(error) => self.error = Some(error),
                    }
                }
                self.servers = servers;
                if self
                    .selected
                    .is_some_and(|index| index >= self.servers.len())
                {
                    self.selected = None;
                }
            }
            Err(error) => self.error = Some(error),
        }
    }

    pub(super) fn request_versions(&mut self, kind: ServerType) {
        self.version_loading = true;
        self.create_versions.clear();
        self.create_version.clear();
        let sender = self.sender.clone();
        thread::spawn(move || {
            let result = versions::versions_for(kind);
            let _ = sender.send(WorkerResult::Versions(kind, result));
        });
    }

    pub(super) fn request_transfer_versions(&mut self, kind: ServerType) {
        self.transfer_loading = true;
        self.transfer_versions.clear();
        self.transfer_version.clear();
        self.status = self.t("mc_update_checking");
        let sender = self.sender.clone();
        thread::spawn(move || {
            let result = versions::versions_for(kind);
            let _ = sender.send(WorkerResult::TransferVersions(kind, result));
        });
    }

    pub(super) fn start_create(&mut self) {
        if self.create_name.trim().is_empty() {
            self.error = Some(self.t("nev_hianyzik"));
            return;
        }
        if self.create_kind.java() && !self.create_eula {
            self.error = Some(self.t("eula_kell"));
            return;
        }
        let Some(paths) = self.paths.clone() else {
            self.error = self.startup_error.clone();
            return;
        };
        let request = CreateRequest {
            name: self.create_name.trim().to_owned(),
            kind: self.create_kind,
            version: self.create_version.clone(),
            ram_mb: if self.create_kind.java() {
                self.create_ram
            } else {
                0
            },
            properties: self.create_properties.clone(),
            transfer_from: None,
            transfer_base_name: None,
        };
        self.create_loading = true;
        self.progress = 0;
        self.task_text = self.t("keszul");
        let sender = self.sender.clone();
        thread::spawn(move || {
            let result = create::create_server(&paths, &request, |text, progress| {
                let _ = sender.send(WorkerResult::CreateProgress(text.to_owned(), progress));
            });
            let _ = sender.send(WorkerResult::Created(result));
        });
    }

    pub(super) fn check_update(&mut self, index: usize) {
        if let Some(server) = self.servers.get(index) {
            let path = server.meta.path.clone();
            let sender = self.sender.clone();
            thread::spawn(move || {
                let _ = sender.send(WorkerResult::UpdateAvailable(
                    index,
                    create::server_update_available(&path),
                ));
            });
            self.update_checking = true;
            self.status = self.t("jar_update_checking");
        }
    }

    fn start_server(&mut self, index: usize) {
        let Some(paths) = self.paths.clone() else {
            return;
        };
        let Some(server) = self.servers.get_mut(index) else {
            return;
        };
        if server.is_running() {
            return;
        }
        if self.update_installing.contains(&server.meta.path) {
            return;
        }
        if let Some(kind) = server.meta.kind()
            && kind.java()
        {
            let major = server
                .meta
                .value
                .get("java")
                .and_then(Value::as_u64)
                .unwrap_or(17) as u32;
            if downloads::java_path(&paths, major).is_none() {
                let server_path = server.meta.path.clone();
                let pending = self.java_starting.entry(major).or_default();
                if pending.contains(&server_path) {
                    return;
                }
                let start_download = pending.is_empty();
                pending.push(server_path);
                if !start_download {
                    return;
                }
                self.status = i18n::format(
                    &self.language,
                    "java_letoltes",
                    &[("verzio", &major.to_string())],
                );
                let sender = self.sender.clone();
                thread::spawn(move || {
                    let result = downloads::download_java(&paths, major);
                    let _ = sender.send(WorkerResult::JavaPrepared(major, result));
                });
                return;
            }
        }
        if let Err(error) = server.start(&paths) {
            self.error = Some(error);
        }
    }

    fn install_update(&mut self, index: usize) {
        if let Some(server) = self.servers.get_mut(index) {
            if server.is_running() {
                self.error = Some(self.t("jar_update_running"));
                return;
            }
            let path = server.meta.path.clone();
            if self.transfer_source.as_ref() == Some(&path)
                || !self.update_installing.insert(path.clone())
            {
                self.error = Some(self.t("mc_transfer_busy"));
                return;
            }
            let sender = self.sender.clone();
            let worker_path = path.clone();
            thread::spawn(move || {
                let _ = sender.send(WorkerResult::Updated(
                    worker_path.clone(),
                    create::server_update(&worker_path),
                ));
            });
            self.status = self.t("jar_update_downloading");
        }
    }

    pub(super) fn start_transfer(&mut self, index: usize) {
        if self.transfer_source.is_some() {
            self.error = Some(self.t("mc_transfer_busy"));
            return;
        }
        let Some(server) = self.servers.get_mut(index) else {
            return;
        };
        if server.is_running() {
            self.error = Some(self.t("elobb_alljon_le"));
            return;
        }
        let Some(paths) = self.paths.clone() else {
            return;
        };
        let Some(kind) = server.meta.kind() else {
            return;
        };
        let version = self.transfer_version.clone();
        if version.is_empty() {
            return;
        }
        let base = server.meta.name().to_owned();
        let transfer_name = format!("{base} ({version})");
        let directory_name = match create::sanitize_server_name(&transfer_name) {
            Ok(name) => name,
            Err(error) => {
                self.error = Some(error);
                return;
            }
        };
        if paths.servers.join(directory_name).exists() {
            self.error = Some(i18n::format(
                &self.language,
                "mc_transfer_exists",
                &[("nev", &transfer_name)],
            ));
            return;
        }
        let ram = server
            .meta
            .value
            .get("ram")
            .and_then(Value::as_u64)
            .unwrap_or(2048);
        let source = server.meta.path.clone();
        let properties = properties::read(
            &source.join("server.properties"),
            kind != ServerType::Bedrock,
        )
        .unwrap_or_default();
        let request = CreateRequest {
            name: transfer_name,
            kind,
            version,
            ram_mb: ram,
            properties,
            transfer_from: Some(source.clone()),
            transfer_base_name: Some(base),
        };
        self.create_loading = true;
        self.transfer_source = Some(source.clone());
        self.progress = 0;
        self.task_text = self.t("keszul");
        let sender = self.sender.clone();
        thread::spawn(move || {
            let result = create::create_server(&paths, &request, |text, progress| {
                let _ = sender.send(WorkerResult::CreateProgress(text.to_owned(), progress));
            });
            let _ = sender.send(WorkerResult::Created(result));
        });
    }

    pub(super) fn add_player(&mut self, index: usize, name: String) {
        let Some(server) = self.servers.get_mut(index) else {
            return;
        };
        let kind = server.meta.kind().unwrap_or(ServerType::Vanilla);
        if kind == ServerType::Bedrock {
            if server.is_running() {
                if let Err(error) = server.send_command(&format!("allowlist add {name}")) {
                    self.error = Some(error);
                }
            } else if let Err(error) = write_whitelist(server, &name, None) {
                self.error = Some(error);
            }
            return;
        }
        if server.is_running() {
            if let Err(error) = server.send_command(&format!("whitelist add {name}")) {
                self.error = Some(error);
            }
            return;
        }
        let cached_uuid = fs::read_to_string(server.meta.path.join("usercache.json"))
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .and_then(|cache| {
                cache.as_array()?.iter().find_map(|entry| {
                    let player_name = entry.get("name").and_then(Value::as_str)?;
                    player_name
                        .eq_ignore_ascii_case(&name)
                        .then(|| entry.get("uuid").and_then(Value::as_str).map(str::to_owned))
                        .flatten()
                })
            });
        if let Some(uuid) = cached_uuid {
            if let Err(error) = write_whitelist(server, &name, Some(&uuid)) {
                self.error = Some(error);
            }
            return;
        }
        let online_mode = properties::read(&server.meta.path.join("server.properties"), true)
            .ok()
            .and_then(|properties| properties.get("online-mode").cloned())
            .is_none_or(|value| value.eq_ignore_ascii_case("true"));
        let sender = self.sender.clone();
        thread::spawn(move || {
            let result = cubiclantern_core::players::player_uuid(&name, online_mode);
            let _ = sender.send(WorkerResult::PlayerUuid(index, name, result));
        });
    }

    pub(super) fn toggle_playit(&mut self, index: usize) {
        let Some(paths) = self.paths.clone() else {
            return;
        };
        let Some(server) = self.servers.get_mut(index) else {
            return;
        };
        if server.playit_running() {
            if let Err(error) = server.stop_playit() {
                self.error = Some(error);
            }
            return;
        }
        let secret = match cubiclantern_core::tunnels::playit_secret_path(&paths, &server.meta.path)
        {
            Ok(secret) => secret,
            Err(error) => {
                self.error = Some(error);
                return;
            }
        };
        if secret.is_file() {
            self.download_playit_agent(index, paths);
            return;
        }
        self.request_playit_claim(index);
    }

    fn request_playit_claim(&mut self, index: usize) {
        if self.playit_pending.is_some() {
            self.status = self.t("playit_kapcsolas");
            return;
        }
        let (code, url) = cubiclantern_core::tunnels::new_playit_claim();
        self.playit_claim_url = url.clone();
        self.playit_pending = Some(index);
        self.status = self.t("playit_kapcsolas");
        if let Err(error) = open::that(&url) {
            self.error = Some(format!("Opening Playit claim URL: {error}"));
        }
        let sender = self.sender.clone();
        thread::spawn(move || {
            let result = cubiclantern_core::tunnels::claim_playit_key(&code);
            let _ = sender.send(WorkerResult::PlayitClaimed(index, result));
        });
    }

    fn reauthenticate_playit(&mut self, index: usize) {
        let Some(paths) = self.paths.clone() else {
            return;
        };
        let Some(server) = self.servers.get_mut(index) else {
            return;
        };
        if let Err(error) = server.stop_playit() {
            self.error = Some(error);
            return;
        }
        let secret = match cubiclantern_core::tunnels::playit_secret_path(&paths, &server.meta.path)
        {
            Ok(secret) => secret,
            Err(error) => {
                self.error = Some(error);
                return;
            }
        };
        match fs::remove_file(&secret) {
            Ok(()) => self.request_playit_claim(index),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                self.request_playit_claim(index)
            }
            Err(error) => self.error = Some(format!("Removing expired Playit key: {error}")),
        }
    }

    fn download_playit_agent(&mut self, index: usize, paths: AppPaths) {
        self.playit_pending = Some(index);
        self.status = self.t("playit_letoltes");
        let sender = self.sender.clone();
        thread::spawn(move || {
            let result = cubiclantern_core::tunnels::playit_binary(&paths).map(|_| ());
            let _ = sender.send(WorkerResult::PlayitDownloaded(index, result));
        });
    }

    pub(super) fn toggle_pinggy(&mut self, index: usize) {
        let Some(paths) = self.paths.clone() else {
            return;
        };
        let Some(server) = self.servers.get_mut(index) else {
            return;
        };
        if server.pinggy_active() {
            if let Err(error) = server.stop_pinggy(true) {
                self.error = Some(error);
            }
        } else {
            let tunnels = server
                .meta
                .value
                .get("pinggy")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .filter(|tunnel| tunnel.get("engedelyezve").and_then(Value::as_bool) == Some(true))
                .collect::<Vec<_>>();
            let cli = cubiclantern_core::tunnels::pinggy_binary(&paths);
            if cli.is_none()
                && tunnels
                    .iter()
                    .any(|tunnel| tunnel.get("tipus").and_then(Value::as_str) == Some("udp"))
            {
                self.error = Some(self.t("pinggy_hianyzik"));
                return;
            }
            let ssh = cubiclantern_core::tunnels::find_in_path(if cfg!(windows) {
                "ssh.exe"
            } else {
                "ssh"
            });
            if cli.is_none()
                && ssh.is_none()
                && tunnels
                    .iter()
                    .any(|tunnel| tunnel.get("tipus").and_then(Value::as_str) != Some("udp"))
            {
                self.error = Some(self.t("pinggy_ssh_hianyzik"));
                return;
            }
            if let Err(error) = server.start_pinggy(&paths, false) {
                self.error = Some(error);
            }
        }
    }

    pub(super) fn create_backup(&mut self, index: usize) {
        let Some(server) = self.servers.get(index) else {
            return;
        };
        let path = server.meta.path.clone();
        let meta = server.meta.clone();
        let sender = self.sender.clone();
        thread::spawn(move || {
            let result = backup::create_backup(&path, &meta);
            let _ = sender.send(WorkerResult::Backup(index, result));
        });
        self.status = self.t("backup_running");
    }

    pub(super) fn delete_player_data(&mut self, index: usize, name: String) {
        let Some(server) = self.servers.get_mut(index) else {
            return;
        };
        if self.transfer_source.as_ref() == Some(&server.meta.path) {
            self.error = Some(self.t("mc_transfer_busy"));
            return;
        }
        let path = server.meta.path.clone();
        let running = server.is_running();
        let player_online = server.online_players().iter().any(|player| player == &name);
        if running
            && player_online
            && let Err(error) = server.send_command(&format!("kick {name}"))
        {
            self.error = Some(error);
            return;
        }
        let sender = self.sender.clone();
        thread::spawn(move || {
            if running && player_online {
                thread::sleep(Duration::from_millis(1500));
            }
            let result = players::delete_player_data(&path, &name);
            let _ = sender.send(WorkerResult::PlayerDataDeleted(result));
        });
    }

    pub(super) fn regenerate_world(&mut self, index: usize) {
        let Some(server) = self.servers.get_mut(index) else {
            return;
        };
        if self.transfer_source.as_ref() == Some(&server.meta.path) {
            self.error = Some(self.t("mc_transfer_busy"));
            return;
        }
        let running = server.is_running();
        let path = server.meta.path.clone();
        let kind = server.meta.kind().unwrap_or(ServerType::Vanilla);
        if running {
            self.error = Some(self.t("elobb_alljon_le"));
            return;
        }
        let seed = self.world_seed.trim().to_owned();
        let result = (|| {
            for world in backup::world_directories(&path, kind)? {
                if world.exists() {
                    fs::remove_dir_all(&world)
                        .map_err(|error| format!("Deleting world {}: {error}", world.display()))?;
                }
            }
            properties::write(
                &path.join("server.properties"),
                &BTreeMap::from([("level-seed".into(), seed)]),
                kind != ServerType::Bedrock,
            )
        })();
        match result {
            Ok(()) => self.status = self.t("vilag_ujra_kesz"),
            Err(error) => self.error = Some(error),
        }
    }

    fn import_world(&mut self, index: usize, import: PendingWorldImport) {
        let Some(server) = self.servers.get_mut(index) else {
            return;
        };
        if self.transfer_source.as_ref() == Some(&server.meta.path) {
            self.error = Some(self.t("mc_transfer_busy"));
            return;
        }
        let path = server.meta.path.clone();
        let kind = server.meta.kind().unwrap_or(ServerType::Vanilla);
        let running = server.is_running();
        if running {
            self.error = Some(self.t("elobb_alljon_le"));
            return;
        }
        let result = match import {
            PendingWorldImport::Directory(source) => match screens::find_world(&source, kind) {
                Some(world) => screens::install_world(&path, kind, &world),
                None => Err(self.t("vilag_nem_talalt")),
            },
            PendingWorldImport::Zip(archive) => screens::import_world_zip(&path, kind, &archive),
        };
        match result {
            Ok(()) => self.status = self.t("vilag_feltoltve"),
            Err(error) => self.error = Some(error),
        }
    }

    pub(super) fn check_app_update(&mut self) {
        self.app_update_checking = true;
        let sender = self.sender.clone();
        thread::spawn(move || {
            let result = (|| {
                let platform = if cfg!(windows) { "windows" } else { "linux" };
                let response = cubiclantern_core::network::get_text(
                    "https://zoardgodor.github.io/CubicLantern/version.txt",
                    std::time::Duration::from_secs(8),
                )?;
                let remote = response.lines().find_map(|line| {
                    let (name, version) = line.split_once('=')?;
                    (name.trim().eq_ignore_ascii_case(platform)).then(|| version.trim().to_owned())
                });
                let Some(remote) = remote else {
                    return Err(format!("No version entry for {platform}."));
                };
                let local = if cfg!(windows) { "v2.0.0" } else { "v2.0.0L" };
                Ok(compare_app_versions(&remote, local).then_some(remote))
            })();
            let _ = sender.send(WorkerResult::AppUpdate(result));
        });
    }

    fn handle_workers(&mut self) {
        loop {
            let event = match self.receiver.try_recv() {
                Ok(event) => event,
                Err(TryRecvError::Empty | TryRecvError::Disconnected) => break,
            };
            match event {
                WorkerResult::Versions(kind, result) => {
                    if kind != self.create_kind {
                        continue;
                    }
                    self.version_loading = false;
                    match result {
                        Ok(versions) => {
                            self.create_version = versions.first().cloned().unwrap_or_default();
                            self.create_versions = versions;
                        }
                        Err(error) => self.error = Some(error),
                    }
                }
                WorkerResult::TransferVersions(kind, result) => {
                    self.transfer_loading = false;
                    match result {
                        Ok(versions) => {
                            let current = self
                                .selected
                                .and_then(|index| self.servers.get(index))
                                .map(|server| server.meta.version().to_owned())
                                .unwrap_or_default();
                            self.transfer_versions = versions
                                .into_iter()
                                .filter(|version| {
                                    versions::numeric_parts(version)
                                        > versions::numeric_parts(&current)
                                })
                                .collect();
                            self.transfer_version =
                                self.transfer_versions.first().cloned().unwrap_or_default();
                            self.status = if let Some(version) = self.transfer_versions.first() {
                                i18n::format(
                                    &self.language,
                                    "mc_update_available",
                                    &[("verzio", version)],
                                )
                            } else {
                                self.t("mc_update_none")
                            };
                        }
                        Err(error) => {
                            self.error = Some(i18n::format(
                                &self.language,
                                "mc_update_error",
                                &[("hiba", &error)],
                            ));
                        }
                    }
                    if self
                        .selected
                        .and_then(|index| self.servers.get(index))
                        .and_then(|server| server.meta.kind())
                        != Some(kind)
                    {
                        self.transfer_versions.clear();
                        self.transfer_version.clear();
                    }
                }
                WorkerResult::CreateProgress(text, progress) => {
                    self.task_text = text;
                    self.progress = progress;
                }
                WorkerResult::Created(result) => {
                    self.create_loading = false;
                    self.transfer_source = None;
                    match result {
                        Ok(path) => {
                            self.status = self.t("kesz");
                            self.create_open = false;
                            self.reload_servers();
                            self.selected = self
                                .servers
                                .iter()
                                .position(|server| server.meta.path == path);
                        }
                        Err(error) => self.error = Some(error),
                    }
                }
                WorkerResult::Updated(path, result) => {
                    self.update_installing.remove(&path);
                    match result {
                        Ok(Some(version)) => {
                            self.status = i18n::format(
                                &self.language,
                                "jar_update_done",
                                &[("verzio", &version)],
                            );
                            if let Some(server) = self
                                .servers
                                .iter_mut()
                                .find(|server| server.meta.path == path)
                            {
                                if let Ok(updated) = ServerMeta::load(&server.meta.path) {
                                    server.meta = updated;
                                }
                            }
                        }
                        Ok(None) => self.status = self.t("jar_update_none"),
                        Err(error) => self.error = Some(error),
                    }
                }
                WorkerResult::UpdateAvailable(index, result) => {
                    self.update_checking = false;
                    match result {
                        Ok(Some(version)) => {
                            self.update_confirmation = Some((index, version));
                        }
                        Ok(None) => self.status = self.t("jar_update_none"),
                        Err(error) => self.error = Some(error),
                    }
                }
                WorkerResult::JavaPrepared(major, result) => {
                    let waiting = self.java_starting.remove(&major).unwrap_or_default();
                    match result {
                        Ok(_) => {
                            if let Some(paths) = self.paths.clone() {
                                for path in waiting {
                                    if let Some(server) = self
                                        .servers
                                        .iter_mut()
                                        .find(|server| server.meta.path == path)
                                        && let Err(error) = server.start(&paths)
                                    {
                                        self.error = Some(error);
                                    }
                                }
                            }
                        }
                        Err(error) => self.error = Some(error),
                    }
                }
                WorkerResult::Backup(index, result) => match result {
                    Ok(path) => {
                        self.status = i18n::format(
                            &self.language,
                            "backup_saved",
                            &[("fajl", &path.display().to_string())],
                        );
                        let _ = index;
                    }
                    Err(error) => self.error = Some(error),
                },
                WorkerResult::JavaDeleted(result) => match result {
                    Ok(()) => self.status = self.t("java_torles_kesz"),
                    Err(error) => self.error = Some(error),
                },
                WorkerResult::AppUpdate(result) => {
                    self.app_update_checking = false;
                    match result {
                        Ok(Some(version)) => {
                            self.status = i18n::format(
                                &self.language,
                                "app_update_prompt",
                                &[("verzio", &version)],
                            );
                            self.app_update_confirmation = Some(version);
                        }
                        Ok(None) => self.status = self.t("app_update_none"),
                        Err(error) => self.error = Some(error),
                    }
                }
                WorkerResult::PlayerUuid(index, name, result) => {
                    if let Some(server) = self.servers.get_mut(index) {
                        match result {
                            Ok(uuid) => {
                                if let Err(error) = write_whitelist(server, &name, Some(&uuid)) {
                                    self.error = Some(error);
                                }
                            }
                            Err(error) => self.error = Some(error),
                        }
                    }
                }
                WorkerResult::PlayerDataDeleted(result) => match result {
                    Ok(count) => {
                        let count = count.to_string();
                        self.status =
                            i18n::format(&self.language, "adat_torolve", &[("db", &count)]);
                    }
                    Err(error) => self.error = Some(error),
                },
                WorkerResult::PlayitClaimed(index, result) => match result {
                    Ok(key) => {
                        self.playit_claim_url.clear();
                        if let (Some(paths), Some(server)) = (&self.paths, self.servers.get(index))
                        {
                            match cubiclantern_core::tunnels::playit_secret_path(
                                paths,
                                &server.meta.path,
                            )
                            .and_then(|path| {
                                cubiclantern_core::tunnels::save_playit_key(&path, &key)
                            }) {
                                Ok(()) => {
                                    if let Some(paths) = self.paths.clone() {
                                        self.download_playit_agent(index, paths);
                                    }
                                }
                                Err(error) => {
                                    self.playit_pending = None;
                                    self.error = Some(error);
                                }
                            }
                        }
                    }
                    Err(error) => {
                        self.playit_pending = None;
                        self.error = Some(error);
                    }
                },
                WorkerResult::PlayitDownloaded(index, result) => {
                    self.playit_pending = None;
                    match result {
                        Ok(()) => {
                            if let (Some(paths), Some(server)) =
                                (&self.paths, self.servers.get_mut(index))
                            {
                                match server.start_playit(paths) {
                                    Ok(()) => self.status = self.t("playit_fut"),
                                    Err(error) => self.error = Some(error),
                                }
                            }
                        }
                        Err(error) => self.error = Some(error),
                    }
                }
            }
        }
    }

    fn draw_sidebar(&mut self, context: &egui::Context) {
        egui::SidePanel::left("server-list")
            .resizable(true)
            .default_width(255.0)
            .min_width(190.0)
            .show(context, |ui| {
                ui.horizontal(|ui| {
                    ui.heading(self.t("cim"));
                    if ui.button(self.t("szerver_letrehozasa")).clicked() {
                        self.open_create_dialog();
                    }
                });
                ui.separator();
                if self.servers.is_empty() {
                    ui.label(self.t("nincs_szerver"));
                    ui.label(self.t("nincs_szerver_leiras"));
                }
                egui::ScrollArea::vertical().show(ui, |ui| {
                    let mut chosen = None;
                    let entries = self
                        .servers
                        .iter_mut()
                        .map(|server| {
                            (
                                server.meta.name().to_owned(),
                                server.meta.kind().map(ServerType::label).unwrap_or("?"),
                                server.meta.version().to_owned(),
                                server.is_running(),
                            )
                        })
                        .collect::<Vec<_>>();
                    for (index, (name, kind, version, running)) in entries.iter().enumerate() {
                        let selected = self.selected == Some(index);
                        let label = format!(
                            "{} {}\n{} · {}",
                            if *running { "●" } else { "○" },
                            name,
                            kind,
                            version
                        );
                        if ui
                            .selectable_label(selected, RichText::new(label).size(13.0))
                            .clicked()
                        {
                            chosen = Some(index);
                        }
                    }
                    if let Some(index) = chosen {
                        self.selected = Some(index);
                        self.application_settings_open = false;
                        self.page = Page::Control;
                    }
                });
                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    if ui.button(self.t("app_settings_title")).clicked() {
                        self.selected = None;
                        self.application_settings_open = true;
                    }
                });
            });
    }

    fn open_create_dialog(&mut self) {
        self.create_open = true;
        self.create_name.clear();
        self.create_eula = false;
        self.create_kind = ServerType::Vanilla;
        self.create_properties = default_properties(ServerType::Vanilla);
        self.request_versions(ServerType::Vanilla);
    }

    fn draw_home(&mut self, context: &egui::Context) {
        egui::CentralPanel::default().show(context, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(ui.available_height() * 0.3);
                ui.heading(self.t("cim"));
                if self.servers.is_empty() {
                    ui.label(self.t("nincs_szerver"));
                    ui.label(self.t("nincs_szerver_leiras"));
                } else {
                    ui.label(self.t("server_select_hint"));
                }
                if ui.button(self.t("szerver_letrehozasa")).clicked() {
                    self.open_create_dialog();
                }
            });
        });
    }

    fn draw_selected(&mut self, context: &egui::Context) {
        let Some(index) = self.selected.filter(|index| *index < self.servers.len()) else {
            if self.application_settings_open {
                self.draw_application_settings(context);
            } else {
                self.draw_home(context);
            }
            return;
        };
        let opened = self.servers[index].meta.path.clone();
        if self.last_opened_server.as_ref() != Some(&opened) {
            self.last_opened_server = Some(opened);
            self.reset_page_fields(index);
            self.playit_address_edit = self.servers[index]
                .meta
                .value
                .get("playitcim")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            self.check_update(index);
        }
        let mut start = false;
        let mut stop = false;
        let mut restart = false;
        let name = self.servers[index].meta.name().to_owned();
        let version = self.servers[index].meta.version().to_owned();
        let kind = self.servers[index]
            .meta
            .kind()
            .unwrap_or(ServerType::Vanilla);
        let running = self.servers[index].is_running();
        let server_path = self.servers[index].meta.path.clone();
        let transfer_busy = self.transfer_source.as_ref() == Some(&server_path);
        let update_installing = self.update_installing.contains(&server_path);
        let server_busy = transfer_busy || update_installing;
        let java_starting = self
            .java_starting
            .values()
            .any(|paths| paths.contains(&server_path));
        egui::CentralPanel::default().show(context, |ui| {
            ui.horizontal(|ui| {
                if ui.button(self.t("vissza")).clicked() {
                    self.selected = None;
                    self.application_settings_open = false;
                }
                ui.heading(&name);
                ui.label(format!("{} · {version}", kind.label()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(self.t("mappa_megnyitas")).clicked() {
                        let _ = open::that(&self.servers[index].meta.path);
                    }
                    if ui.button(self.t("restart")).clicked() && running {
                        restart = true;
                    }
                    if ui.button(self.t("stop")).clicked() && running {
                        stop = true;
                    }
                    if ui
                        .add_enabled(
                            !running && !server_busy && !java_starting,
                            egui::Button::new(self.t("start")),
                        )
                        .clicked()
                    {
                        start = true;
                    }
                    if running && ui.button(self.t("kill")).clicked() {
                        self.force_stop_confirmation = Some(index);
                    }
                });
            });
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                for page in [
                    Page::Control,
                    Page::World,
                    Page::Players,
                    Page::Backups,
                    Page::Mods,
                    Page::Plugins,
                    Page::Settings,
                ] {
                    if ui
                        .selectable_label(self.page == page, self.t(page.key()))
                        .clicked()
                    {
                        self.page = page;
                        self.reset_page_fields(index);
                    }
                }
            });
            ui.separator();
            if server_busy {
                ui.label(if transfer_busy {
                    self.t("mc_transfer_busy")
                } else {
                    self.t("jar_update_downloading")
                });
            }
            ui.add_enabled_ui(!server_busy, |ui| match self.page {
                Page::Control => self.draw_control(ui, index, kind, running),
                Page::World => self.draw_world(ui, index, kind),
                Page::Players => self.draw_players(ui, index, kind),
                Page::Backups => self.draw_backups(ui, index, kind),
                Page::Mods => self.draw_mods(ui, index, "mods"),
                Page::Plugins => self.draw_mods(ui, index, "plugins"),
                Page::Settings => self.draw_server_settings(ui, index, kind),
            });
        });
        if start {
            self.start_server(index);
        }
        if stop {
            if let Err(error) = self.servers[index].stop() {
                self.error = Some(error);
            }
        }
        if restart {
            if let Err(error) = self.servers[index].restart() {
                self.error = Some(error);
            }
        }
    }

    pub(super) fn reset_page_fields(&mut self, index: usize) {
        if let Some(server) = self.servers.get_mut(index) {
            let backup = server.meta.value.get("backup").cloned().unwrap_or_default();
            self.backup_enabled = backup
                .get("engedelyezve")
                .and_then(Value::as_bool)
                .unwrap_or(true);
            self.backup_start = backup
                .get("indulaskor")
                .and_then(Value::as_bool)
                .unwrap_or(true);
            self.backup_interval = backup
                .get("intervallum")
                .and_then(Value::as_u64)
                .unwrap_or(30);
            self.backup_keep = backup.get("megtart").and_then(Value::as_u64).unwrap_or(10);
            self.backup_tag = backup
                .get("elo_tag")
                .and_then(Value::as_str)
                .unwrap_or("backup")
                .to_owned();
            self.backup_path = backup
                .get("mappa")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            self.server_name_edit = server.meta.name().to_owned();
            self.ram_edit = server
                .meta
                .value
                .get("ram")
                .and_then(Value::as_u64)
                .unwrap_or(2048)
                .to_string();
            self.java_edit = server
                .meta
                .value
                .get("java")
                .and_then(Value::as_u64)
                .unwrap_or(17)
                .to_string();
            self.world_seed = properties::read(
                &server.meta.path.join("server.properties"),
                server.meta.kind() != Some(ServerType::Bedrock),
            )
            .unwrap_or_default()
            .get("level-seed")
            .cloned()
            .unwrap_or_default();
            let mut property_values =
                default_properties(server.meta.kind().unwrap_or(ServerType::Vanilla));
            property_values.extend(
                properties::read(
                    &server.meta.path.join("server.properties"),
                    server.meta.kind() != Some(ServerType::Bedrock),
                )
                .unwrap_or_default(),
            );
            self.properties_map = property_values;
            self.property_edits = self.properties_map.clone();
            self.pumpkin_config =
                fs::read_to_string(server.meta.path.join("pumpkin.toml")).unwrap_or_default();
        }
    }

    pub(super) fn draw_control(
        &mut self,
        ui: &mut egui::Ui,
        index: usize,
        kind: ServerType,
        running: bool,
    ) {
        ui.horizontal(|ui| {
            ui.label(if running {
                self.t("fut")
            } else {
                self.t("all")
            });
            let memory = self.servers[index].memory_mib();
            ui.label(format!("{}: {memory} MB", self.t("memoria")));
            if ui.button(self.t("app_update_check_button")).clicked() {
                self.check_app_update();
            }
        });
        ui.separator();
        let logs = &self.servers[index].lines;
        let mut send = false;
        egui::ScrollArea::vertical()
            .stick_to_bottom(true)
            .max_height(ui.available_height().max(260.0) - 65.0)
            .show(ui, |ui| {
                for line in logs.iter().rev().take(500).rev() {
                    ui.monospace(line);
                }
            });
        ui.horizontal(|ui| {
            let hint = self.t("konzol_bevitel");
            let response = ui.add(
                egui::TextEdit::singleline(&mut self.command_input)
                    .hint_text(hint)
                    .desired_width(f32::INFINITY),
            );
            if response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                send = true;
            }
            if ui.button(self.t("kuldes")).clicked() {
                send = true;
            }
        });
        ui.separator();
        let playit_running = self.servers[index].playit_running();
        let playit_status = self.servers[index].playit_status().to_owned();
        let playit_address = self.servers[index]
            .meta
            .value
            .get("playitcim")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let server_port = properties::read(
            &self.servers[index].meta.path.join("server.properties"),
            kind != ServerType::Bedrock,
        )
        .ok()
        .and_then(|values| {
            values
                .get("server-port")
                .and_then(|port| port.parse::<u16>().ok())
        })
        .unwrap_or(if kind == ServerType::Bedrock {
            19132
        } else {
            25565
        });
        let pinggy_running = self.servers[index].pinggy_active();
        let mut toggle_playit = false;
        let mut toggle_pinggy = false;
        let mut pinggy_restart = false;
        let mut tunnels_changed = false;
        let mut pinggy_import = false;
        let mut pinggy_remove = false;
        let mut tunnels = self.servers[index]
            .meta
            .value
            .get("pinggy")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_else(|| {
                let port = if kind == ServerType::Bedrock { 19132 } else { 25565 };
                vec![
                    json!({"engedelyezve": true, "tipus": if kind == ServerType::Bedrock {"udp"} else {"tcp"}, "port": port, "jelszo": ""}),
                    json!({"engedelyezve": false, "tipus": "udp", "port": 19132, "jelszo": ""}),
                    json!({"engedelyezve": false, "tipus": "http", "port": 8000, "jelszo": ""}),
                ]
            });
        ui.horizontal(|ui| {
            ui.heading(self.t("playit_doboz"));
            if ui
                .button(if playit_running {
                    self.t("playit_ki")
                } else {
                    self.t("playit_be")
                })
                .clicked()
            {
                toggle_playit = true;
            }
            ui.label(if playit_status.is_empty() {
                if playit_running {
                    self.t("playit_fut")
                } else {
                    self.t("playit_nincs")
                }
            } else {
                playit_status.clone()
            });
            ui.label(self.t("playit_cim"));
            let address_response = ui.add(
                egui::TextEdit::singleline(&mut self.playit_address_edit).desired_width(220.0),
            );
            if address_response.lost_focus() && self.playit_address_edit != playit_address {
                let server = &mut self.servers[index];
                server.meta.set(
                    "playitcim",
                    Value::String(self.playit_address_edit.trim().to_owned()),
                );
                if let Err(error) = server.meta.save() {
                    self.error = Some(error);
                }
            } else if !address_response.has_focus() && !address_response.lost_focus() {
                self.playit_address_edit = playit_address.clone();
            }
            if !self.playit_address_edit.is_empty() {
                if ui.button(self.t("masolas")).clicked() {
                    ui.ctx().copy_text(self.playit_address_edit.clone());
                }
            }
        });
        ui.label(i18n::format(
            &self.language,
            "playit_tipp",
            &[("port", &server_port.to_string())],
        ));
        if playit_status.contains("https://playit.gg/claim/") {
            ui.hyperlink_to(
                self.t("playit_claim"),
                &playit_status[playit_status.find("https://").unwrap_or(0)..],
            );
        }
        ui.collapsing(self.t("pinggy_doboz"), |ui| {
            let lan = local_ipv4_address().unwrap_or_else(|| self.t("pinggy_lan_nincs"));
            ui.label(i18n::format(
                &self.language,
                "pinggy_csatlakozas",
                &[("port", &server_port.to_string()), ("lan", &lan)],
            ));
            ui.label(self.t("pinggy_info"));
            ui.label(self.t("pinggy_window"));
            for (position, tunnel) in tunnels.iter_mut().enumerate() {
                let mut enabled = tunnel
                    .get("engedelyezve")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let mut tunnel_type = tunnel
                    .get("tipus")
                    .and_then(Value::as_str)
                    .unwrap_or("tcp")
                    .to_owned();
                let mut port =
                    tunnel
                        .get("port")
                        .and_then(Value::as_u64)
                        .unwrap_or(if position == 2 {
                            8000
                        } else if position == 1 {
                            19132
                        } else {
                            25565
                        });
                ui.horizontal(|ui| {
                    tunnels_changed |= ui
                        .checkbox(&mut enabled, format!("{}", position + 1))
                        .changed();
                    egui::ComboBox::from_id_salt(("pinggy-type", position))
                        .selected_text(match tunnel_type.as_str() {
                            "udp" => "UDP / Bedrock",
                            "http" => "HTTP",
                            _ => "TCP",
                        })
                        .show_ui(ui, |ui| {
                            tunnels_changed |= ui
                                .selectable_value(&mut tunnel_type, "tcp".into(), "TCP")
                                .changed();
                            tunnels_changed |= ui
                                .selectable_value(&mut tunnel_type, "udp".into(), "UDP / Bedrock")
                                .changed();
                            tunnels_changed |= ui
                                .selectable_value(&mut tunnel_type, "http".into(), "HTTP")
                                .changed();
                        });
                    ui.label(self.t("pinggy_port"));
                    tunnels_changed |= ui
                        .add(egui::DragValue::new(&mut port).range(1..=65535))
                        .changed();
                });
                *tunnel = json!({
                    "engedelyezve": enabled,
                    "tipus": tunnel_type,
                    "port": port,
                    "jelszo": ""
                });
            }
            if let Some(paths) = &self.paths {
                if let Some(binary) = cubiclantern_core::tunnels::pinggy_binary(paths) {
                    ui.label(format!(
                        "{}: {}",
                        self.t("pinggy_binaris"),
                        binary.display()
                    ));
                } else {
                    ui.label(self.t("pinggy_nincs"));
                }
                ui.label(self.t("pinggy_parancsok"));
                for tunnel in tunnels.iter().filter(|tunnel| {
                    tunnel.get("engedelyezve").and_then(Value::as_bool) == Some(true)
                }) {
                    match cubiclantern_core::tunnels::pinggy_command(paths, tunnel) {
                        Ok((program, args)) => {
                            ui.monospace(format!("{} {}", program.display(), args.join(" ")));
                        }
                        Err(error) => {
                            ui.colored_label(Color32::LIGHT_RED, error);
                        }
                    }
                }
            }
            ui.horizontal(|ui| {
                if ui
                    .button(if pinggy_running {
                        self.t("pinggy_leallit")
                    } else {
                        self.t("pinggy_indit")
                    })
                    .clicked()
                {
                    toggle_pinggy = true;
                }
                if ui
                    .add_enabled(pinggy_running, egui::Button::new(self.t("pinggy_ujra")))
                    .clicked()
                {
                    pinggy_restart = true;
                }
                if ui.button(self.t("pinggy_import")).clicked() {
                    pinggy_import = true;
                }
                if ui
                    .add_enabled(!pinggy_running, egui::Button::new(self.t("pinggy_torles")))
                    .clicked()
                {
                    pinggy_remove = true;
                }
                if ui.button(self.t("pinggy_letoltes")).clicked() {
                    let _ = open::that("https://pinggy.io/cli/");
                }
                ui.label(if pinggy_running {
                    self.t("pinggy_fut")
                } else {
                    self.t("pinggy_all")
                });
            });
            let mut pinggy_notices = self.servers[index]
                .meta
                .value
                .get("pinggyertesites")
                .and_then(Value::as_bool)
                .unwrap_or(true);
            if ui
                .checkbox(&mut pinggy_notices, self.t("pinggy_ertesites"))
                .changed()
            {
                self.servers[index]
                    .meta
                    .set("pinggyertesites", Value::Bool(pinggy_notices));
                if let Err(error) = self.servers[index].meta.save() {
                    self.error = Some(error);
                }
            }
        });
        if tunnels_changed {
            self.servers[index]
                .meta
                .set("pinggy", Value::Array(tunnels));
            if let Err(error) = self.servers[index].meta.save() {
                self.error = Some(error);
            }
        }
        if pinggy_import
            && let Some(file) = rfd::FileDialog::new().pick_file()
            && let Some(paths) = &self.paths
        {
            match cubiclantern_core::tunnels::pinggy_import(paths, &file) {
                Ok(_) => self.status = self.t("pinggy_import_ok"),
                Err(error) => self.error = Some(error),
            }
        }
        if pinggy_remove
            && !pinggy_running
            && let Some(paths) = &self.paths
        {
            match cubiclantern_core::tunnels::pinggy_remove(paths) {
                Ok(true) => self.status = self.t("pinggy_torles_ok"),
                Ok(false) => self.status = self.t("pinggy_torles"),
                Err(error) => self.error = Some(error),
            }
        }
        if toggle_playit {
            self.toggle_playit(index);
        }
        if toggle_pinggy {
            self.toggle_pinggy(index);
        }
        if pinggy_restart
            && let Some(paths) = &self.paths
            && let Err(error) = self.servers[index].restart_pinggy(paths)
        {
            self.error = Some(error);
        }
        if kind == ServerType::Pumpkin {
            ui.label(self.t("pumpkin_fejlesztes"));
        }
        if send && !self.command_input.trim().is_empty() {
            let command = self.command_input.trim().to_owned();
            if let Err(error) = self.servers[index].send_command(&command) {
                self.error = Some(error);
            }
            self.command_input.clear();
        }
    }

    fn draw_application_settings(&mut self, context: &egui::Context) {
        egui::CentralPanel::default().show(context, |ui| {
            ui.horizontal(|ui| {
                ui.heading(self.t("app_settings_title"));
                if ui.button(self.t("vissza")).clicked() {
                    self.application_settings_open = false;
                }
            });
            ui.separator();
            let mut minimize_to_tray = self.minimize_to_tray;
            if ui
                .checkbox(&mut minimize_to_tray, self.t("app_settings_tray"))
                .changed()
            {
                self.minimize_to_tray = minimize_to_tray;
                self.tray_icon = None;
                if let Err(error) = self.save_preference("talca", Value::Bool(minimize_to_tray)) {
                    self.error = Some(error);
                }
            }
            ui.horizontal(|ui| {
                ui.label(self.t("app_settings_language"));
                let mut language = self.language.clone();
                egui::ComboBox::from_id_salt("language")
                    .selected_text(if language == "hu" {
                        "Magyar"
                    } else {
                        "English"
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut language, "en".into(), "English");
                        ui.selectable_value(&mut language, "hu".into(), "Magyar");
                    });
                if language != self.language {
                    self.language = language;
                    if let Err(error) =
                        self.save_preference("nyelv", Value::String(self.language.clone()))
                    {
                        self.error = Some(error);
                    }
                }
            });
            if ui
                .add_enabled(
                    !self.app_update_checking,
                    egui::Button::new(self.t("app_update_check_button")),
                )
                .clicked()
            {
                self.check_app_update();
            }
            if ui.button(self.t("java_torles_gomb")).clicked() {
                let java_server_active = self.servers.iter_mut().any(|server| {
                    server.meta.kind().is_some_and(ServerType::java) && server.is_running()
                });
                if java_server_active
                    || self.create_loading
                    || !self.java_starting.is_empty()
                    || !self.update_installing.is_empty()
                {
                    self.error = Some(self.t("java_torles_aktiv"));
                } else {
                    self.java_delete_confirmation = true;
                }
            }
            ui.hyperlink_to(
                self.t("app_settings_report_bug"),
                "mailto:issues@cubiclantern.xyz",
            );
        });
    }
}

impl eframe::App for DesktopApp {
    fn update(&mut self, context: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_workers();
        self.refresh_tray(context);
        if context.input(|input| input.viewport().close_requested()) && !self.exit_after_stop {
            if self.minimize_to_tray && self.tray_icon.is_some() && !self.tray_exit_requested {
                context.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                context.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            } else {
                self.tray_exit_requested = false;
                let servers_running = self.servers.iter_mut().any(ServerProcess::is_running);
                if servers_running {
                    context.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                    self.close_confirmation = true;
                }
            }
        }
        let mut reauthenticate_playit = Vec::new();
        if let Some(paths) = &self.paths {
            for (index, server) in self.servers.iter_mut().enumerate() {
                if let Err(error) = server.poll(paths) {
                    self.error = Some(error);
                }
                if server.take_playit_reauth_required() {
                    reauthenticate_playit.push(index);
                }
            }
        }
        for index in reauthenticate_playit {
            self.reauthenticate_playit(index);
        }
        if self.exit_after_stop && self.servers.iter_mut().all(|server| !server.is_running()) {
            context.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        self.draw_sidebar(context);
        self.draw_selected(context);
        if self.create_open {
            self.draw_create_window(context);
        }
        if let Some((index, version)) = self.update_confirmation.clone() {
            egui::Window::new(self.t("jar_update_search"))
                .collapsible(false)
                .resizable(false)
                .show(context, |ui| {
                    ui.label(i18n::format(
                        &self.language,
                        "jar_update_available",
                        &[("verzio", &version)],
                    ));
                    ui.horizontal(|ui| {
                        if ui.button(self.t("app_update_now")).clicked() {
                            self.update_confirmation = None;
                            self.install_update(index);
                        }
                        if ui.button(self.t("app_update_later")).clicked() {
                            self.update_confirmation = None;
                        }
                    });
                });
        }
        if let Some((index, version)) = self.transfer_confirmation.clone() {
            egui::Window::new(self.t("mc_transfer_title"))
                .collapsible(false)
                .resizable(false)
                .show(context, |ui| {
                    ui.label(i18n::format(
                        &self.language,
                        "mc_transfer_warning",
                        &[("verzio", &version)],
                    ));
                    ui.horizontal(|ui| {
                        if ui.button(self.t("mc_transfer_now")).clicked() {
                            self.transfer_confirmation = None;
                            self.transfer_version = version;
                            self.start_transfer(index);
                        }
                        if ui.button(self.t("mc_transfer_cancel")).clicked() {
                            self.transfer_confirmation = None;
                        }
                    });
                });
        }
        if let Some(index) = self.force_stop_confirmation {
            egui::Window::new(self.t("kill_cim"))
                .collapsible(false)
                .resizable(false)
                .show(context, |ui| {
                    ui.label(self.t("kill_szoveg"));
                    ui.horizontal(|ui| {
                        if ui.button(self.t("kill")).clicked() {
                            self.force_stop_confirmation = None;
                            if let Err(error) = self.servers[index].force_stop() {
                                self.error = Some(error);
                            }
                        }
                        if ui.button(self.t("megse")).clicked() {
                            self.force_stop_confirmation = None;
                        }
                    });
                });
        }
        if let Some(version) = self.app_update_confirmation.clone() {
            egui::Window::new(self.t("app_update_title"))
                .collapsible(false)
                .resizable(false)
                .show(context, |ui| {
                    ui.label(i18n::format(
                        &self.language,
                        "app_update_prompt",
                        &[("verzio", &version)],
                    ));
                    ui.horizontal(|ui| {
                        if ui.button(self.t("app_update_now")).clicked() {
                            self.app_update_confirmation = None;
                            match open::that("https://cubiclantern.xyz") {
                                Ok(()) => {
                                    for server in &mut self.servers {
                                        let _ = server.stop_playit();
                                        let _ = server.stop_pinggy(true);
                                        if let Err(error) = server.stop() {
                                            self.error = Some(error);
                                        }
                                    }
                                    self.exit_after_stop = true;
                                }
                                Err(error) => {
                                    self.error = Some(i18n::format(
                                        &self.language,
                                        "app_update_error",
                                        &[("hiba", &error.to_string())],
                                    ));
                                }
                            }
                        }
                        if ui.button(self.t("app_update_later")).clicked() {
                            self.app_update_confirmation = None;
                        }
                    });
                });
        }
        if let Some((index, name)) = self.player_delete_confirmation.clone() {
            egui::Window::new(self.t("adat_torles"))
                .collapsible(false)
                .resizable(false)
                .show(context, |ui| {
                    ui.label(i18n::format(
                        &self.language,
                        "adat_torles_kerdes",
                        &[("nev", &name)],
                    ));
                    ui.horizontal(|ui| {
                        if ui.button(self.t("adat_torles")).clicked() {
                            self.player_delete_confirmation = None;
                            self.delete_player_data(index, name);
                        }
                        if ui.button(self.t("megse")).clicked() {
                            self.player_delete_confirmation = None;
                        }
                    });
                });
        }
        if let Some(index) = self.world_reset_confirmation {
            egui::Window::new(self.t("vilag_ujra"))
                .collapsible(false)
                .resizable(false)
                .show(context, |ui| {
                    ui.label(self.t("vilag_ujra_kerdes"));
                    ui.horizontal(|ui| {
                        if ui.button(self.t("vilag_ujra")).clicked() {
                            self.world_reset_confirmation = None;
                            self.regenerate_world(index);
                        }
                        if ui.button(self.t("megse")).clicked() {
                            self.world_reset_confirmation = None;
                        }
                    });
                });
        }
        if let Some(index) = self
            .world_import_confirmation
            .as_ref()
            .map(|(index, _)| *index)
        {
            egui::Window::new(self.t("vilag_csere_kerdes"))
                .collapsible(false)
                .resizable(false)
                .show(context, |ui| {
                    ui.label(self.t("vilag_csere_kerdes"));
                    ui.horizontal(|ui| {
                        if ui.button(self.t("kesz")).clicked() {
                            if let Some((_, import)) = self.world_import_confirmation.take() {
                                self.import_world(index, import);
                            }
                        }
                        if ui.button(self.t("megse")).clicked() {
                            self.world_import_confirmation = None;
                        }
                    });
                });
        }
        if self.java_delete_confirmation {
            egui::Window::new(self.t("java_torles_gomb"))
                .collapsible(false)
                .resizable(false)
                .show(context, |ui| {
                    ui.label(self.t("java_torles_kerdes"));
                    ui.horizontal(|ui| {
                        if ui.button(self.t("torles")).clicked() {
                            self.java_delete_confirmation = false;
                            if let Some(paths) = self.paths.clone() {
                                let sender = self.sender.clone();
                                thread::spawn(move || {
                                    let result = downloads::delete_managed_java(&paths);
                                    let _ = sender.send(WorkerResult::JavaDeleted(result));
                                });
                                self.status = self.t("java_torles_folyamatban");
                            }
                        }
                        if ui.button(self.t("megse")).clicked() {
                            self.java_delete_confirmation = false;
                        }
                    });
                });
        }
        if let Some(path) = self.mod_delete_confirmation.clone() {
            egui::Window::new(self.t("torles"))
                .collapsible(false)
                .resizable(false)
                .show(context, |ui| {
                    ui.label(i18n::format(
                        &self.language,
                        "torles_fajl_kerdes",
                        &[(
                            "nev",
                            &path.file_name().unwrap_or_default().to_string_lossy(),
                        )],
                    ));
                    ui.horizontal(|ui| {
                        if ui.button(self.t("torles")).clicked() {
                            self.mod_delete_confirmation = None;
                            if let Err(error) = fs::remove_file(&path) {
                                self.error = Some(format!("Deleting {}: {error}", path.display()));
                            }
                        }
                        if ui.button(self.t("megse")).clicked() {
                            self.mod_delete_confirmation = None;
                        }
                    });
                });
        }
        if self.close_confirmation {
            egui::Window::new(self.t("kilepes_cim"))
                .collapsible(false)
                .resizable(false)
                .show(context, |ui| {
                    ui.label(self.t("kilepes_szoveg"));
                    ui.horizontal(|ui| {
                        if ui.button(self.t("kilepes")).clicked() {
                            self.close_confirmation = false;
                            for server in &mut self.servers {
                                let _ = server.stop_playit();
                                let _ = server.stop_pinggy(true);
                                if let Err(error) = server.stop() {
                                    self.error = Some(error);
                                }
                            }
                            self.exit_after_stop = true;
                        }
                        if ui.button(self.t("megse")).clicked() {
                            self.close_confirmation = false;
                        }
                    });
                });
        }
        if let Some(error) = self.error.clone() {
            egui::Window::new(self.t("hiba"))
                .collapsible(false)
                .resizable(true)
                .show(context, |ui| {
                    ui.colored_label(Color32::LIGHT_RED, error);
                    if ui.button(self.t("kesz")).clicked() {
                        self.error = None;
                    }
                });
        }
        if !self.status.is_empty() {
            egui::TopBottomPanel::bottom("status").show(context, |ui| {
                ui.horizontal(|ui| {
                    ui.label(&self.status);
                    if self.create_loading {
                        if self.progress < 0 {
                            ui.spinner();
                        } else {
                            ui.add(
                                egui::ProgressBar::new(self.progress as f32 / 100.0)
                                    .desired_width(180.0),
                            );
                        }
                        ui.label(&self.task_text);
                    } else if !self.java_starting.is_empty() {
                        ui.spinner();
                    }
                });
            });
        }
        if let Some(error) = &self.startup_error {
            egui::CentralPanel::default().show(context, |ui| {
                ui.colored_label(Color32::RED, error);
            });
        }
        context.request_repaint_after(std::time::Duration::from_millis(250));
    }
}

fn compare_app_versions(remote: &str, local: &str) -> bool {
    fn parse(version: &str) -> Option<(Vec<u64>, String)> {
        let version = version.trim().strip_prefix('v').unwrap_or(version.trim());
        let split = version
            .find(|ch: char| !ch.is_ascii_digit() && ch != '.')
            .unwrap_or(version.len());
        let numbers = version[..split]
            .split('.')
            .map(str::parse::<u64>)
            .collect::<Result<Vec<_>, _>>()
            .ok()?;
        Some((numbers, version[split..].to_ascii_lowercase()))
    }
    parse(remote)
        .zip(parse(local))
        .is_some_and(|(remote, local)| remote > local)
}

pub fn default_properties(kind: ServerType) -> BTreeMap<String, String> {
    let fields: &[(&str, &str)] = match kind {
        ServerType::Bedrock => &[
            ("server-name", "Dedicated Server"),
            ("server-port", "19132"),
            ("server-portv6", "19133"),
            ("max-players", "10"),
            ("online-mode", "true"),
            ("allow-list", "false"),
            ("gamemode", "survival"),
            ("force-gamemode", "false"),
            ("difficulty", "easy"),
            ("allow-cheats", "false"),
            ("default-player-permission-level", "member"),
            ("player-idle-timeout", "30"),
            ("level-name", "Bedrock level"),
            ("level-seed", ""),
            ("view-distance", "32"),
            ("tick-distance", "4"),
            ("max-threads", "8"),
            ("compression-threshold", "1"),
            ("compression-algorithm", "zlib"),
            ("server-authoritative-movement", "server-auth"),
            ("texturepack-required", "false"),
            ("content-log-file-enabled", "false"),
            ("emit-server-telemetry", "false"),
        ],
        _ => &[
            ("motd", "A Minecraft Server"),
            ("server-port", "25565"),
            ("max-players", "20"),
            ("online-mode", "true"),
            ("gamemode", "survival"),
            ("force-gamemode", "false"),
            ("difficulty", "easy"),
            ("hardcore", "false"),
            ("pvp", "true"),
            ("allow-flight", "false"),
            ("enable-command-block", "false"),
            ("spawn-protection", "16"),
            ("spawn-monsters", "true"),
            ("spawn-animals", "true"),
            ("spawn-npcs", "true"),
            ("player-idle-timeout", "0"),
            ("level-name", "world"),
            ("level-seed", ""),
            ("level-type", "minecraft:normal"),
            ("generate-structures", "true"),
            ("allow-nether", "true"),
            ("max-world-size", "29999984"),
            ("view-distance", "10"),
            ("simulation-distance", "10"),
            ("max-tick-time", "60000"),
            ("network-compression-threshold", "256"),
            ("entity-broadcast-range-percentage", "100"),
            ("sync-chunk-writes", "true"),
            ("use-native-transport", "true"),
            ("enable-status", "true"),
            ("hide-online-players", "false"),
            ("enable-query", "false"),
            ("enforce-secure-profile", "true"),
            ("prevent-proxy-connections", "false"),
            ("rate-limit", "0"),
            ("white-list", "false"),
            ("enforce-whitelist", "false"),
            ("op-permission-level", "4"),
            ("function-permission-level", "2"),
        ],
    };
    fields
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

fn local_ipv4_address() -> Option<String> {
    let socket = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("192.0.2.1:80").ok()?;
    let address = socket.local_addr().ok()?.ip();
    let std::net::IpAddr::V4(address) = address else {
        return None;
    };
    let octets = address.octets();
    if address.is_loopback() || octets[0] == 169 && octets[1] == 254 || address.is_unspecified() {
        return None;
    }
    Some(address.to_string())
}

fn write_whitelist(
    server: &mut ServerProcess,
    name: &str,
    uuid: Option<&str>,
) -> Result<(), String> {
    let kind = server.meta.kind().unwrap_or(ServerType::Vanilla);
    let filename = if kind == ServerType::Bedrock {
        "allowlist.json"
    } else {
        "whitelist.json"
    };
    let path = server.meta.path.join(filename);
    let mut entries = match fs::read_to_string(&path) {
        Ok(text) => serde_json::from_str::<Value>(&text)
            .map_err(|e| format!("Parsing {filename}: {e}"))?
            .as_array()
            .cloned()
            .ok_or_else(|| format!("{filename} must contain a JSON array."))?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(error) => return Err(format!("Reading {filename}: {error}")),
    };
    let exists = entries.iter().any(|entry| {
        entry
            .get("name")
            .and_then(Value::as_str)
            .is_some_and(|existing| existing.eq_ignore_ascii_case(name))
    });
    if !exists {
        let entry = if kind == ServerType::Bedrock {
            json!({"ignoresPlayerLimit": false, "name": name})
        } else {
            json!({"uuid": uuid.ok_or_else(|| "Player UUID is required.".to_owned())?, "name": name})
        };
        entries.push(entry);
        fs::write(
            &path,
            serde_json::to_vec_pretty(&Value::Array(entries)).map_err(|e| e.to_string())?,
        )
        .map_err(|e| format!("Writing {filename}: {e}"))?;
    }
    Ok(())
}
