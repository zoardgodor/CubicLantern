use crate::app::{DesktopApp, PendingWorldImport, default_properties};
use crate::i18n;
use cubiclantern_core::backup;
use cubiclantern_core::metadata::{ServerMeta, ServerType};
use cubiclantern_core::properties;
use eframe::egui;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

impl DesktopApp {
    pub(super) fn draw_create_window(&mut self, context: &egui::Context) {
        let mut close = false;
        let mut create_open = true;
        let mut changed_type = None;
        egui::Window::new(self.t("szerver_letrehozasa"))
            .collapsible(false)
            .resizable(true)
            .default_width(700.0)
            .default_height(650.0)
            .open(&mut create_open)
            .show(context, |ui| {
                ui.horizontal(|ui| {
                    ui.label(self.t("nev"));
                    ui.text_edit_singleline(&mut self.create_name);
                });
                ui.horizontal(|ui| {
                    ui.label(self.t("tipus"));
                    egui::ComboBox::from_id_salt("create-kind")
                        .selected_text(self.create_kind.label())
                        .show_ui(ui, |ui| {
                            for kind in ServerType::all() {
                                if ui
                                    .selectable_label(self.create_kind == *kind, kind.label())
                                    .clicked()
                                {
                                    changed_type = Some(*kind);
                                }
                            }
                        });
                    ui.label(self.t("verzio"));
                    if self.create_kind == ServerType::Pumpkin {
                        ui.label(self.t("legfrissebb"));
                    } else {
                        egui::ComboBox::from_id_salt("create-version")
                            .selected_text(if self.version_loading {
                                self.t("verzio_betoltes")
                            } else {
                                self.create_version.clone()
                            })
                            .show_ui(ui, |ui| {
                                for version in &self.create_versions {
                                    ui.selectable_value(
                                        &mut self.create_version,
                                        version.clone(),
                                        version,
                                    );
                                }
                            });
                    }
                });
                if self.create_kind == ServerType::Pumpkin {
                    ui.label(self.t("pumpkin_fejlesztes"));
                }
                if self.create_kind.java() {
                    ui.horizontal(|ui| {
                        ui.label(self.t("ram"));
                        ui.add(
                            egui::DragValue::new(&mut self.create_ram)
                                .range(512..=262144)
                                .speed(256)
                                .suffix(" MB"),
                        );
                    });
                    let eula_label = self.t("eula_elfogadas");
                    ui.checkbox(&mut self.create_eula, eula_label);
                    egui::ScrollArea::vertical()
                        .max_height(370.0)
                        .show(ui, |ui| {
                            properties_form(ui, &mut self.create_properties);
                        });
                } else if self.create_kind == ServerType::Bedrock {
                    egui::ScrollArea::vertical()
                        .max_height(430.0)
                        .show(ui, |ui| {
                            properties_form(ui, &mut self.create_properties);
                        });
                }
                if self.version_loading {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(self.t("verzio_betoltes"));
                    });
                }
                if self.create_loading {
                    ui.horizontal(|ui| {
                        if self.progress < 0 {
                            ui.spinner();
                        } else {
                            ui.add(
                                egui::ProgressBar::new(self.progress as f32 / 100.0)
                                    .desired_width(220.0),
                            );
                        }
                        ui.label(&self.task_text);
                    });
                }
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(
                            !self.create_loading
                                && !self.version_loading
                                && (self.create_kind == ServerType::Pumpkin
                                    || !self.create_version.is_empty()),
                            egui::Button::new(self.t("letrehozas")),
                        )
                        .clicked()
                    {
                        self.start_create();
                    }
                    if ui
                        .add_enabled(!self.create_loading, egui::Button::new(self.t("megse")))
                        .clicked()
                    {
                        close = true;
                    }
                });
            });
        if let Some(kind) = changed_type {
            self.create_kind = kind;
            self.create_properties = default_properties(kind);
            self.create_eula = false;
            if kind != ServerType::Pumpkin {
                self.request_versions(kind);
            }
        }
        if close {
            self.create_open = false;
        } else if !create_open && !self.create_loading {
            self.create_open = false;
        }
    }

    pub(super) fn draw_world(&mut self, ui: &mut egui::Ui, index: usize, kind: ServerType) {
        let root = self.servers[index].meta.path.clone();
        let transfer_busy = self.transfer_source.as_ref() == Some(&root);
        let worlds = match backup::world_directories(&root, kind) {
            Ok(worlds) => worlds,
            Err(error) => {
                ui.colored_label(egui::Color32::LIGHT_RED, error);
                Vec::new()
            }
        };
        ui.heading(self.t("menu_vilag"));
        ui.label(format!(
            "{}: {}",
            self.t("vilag_nev"),
            worlds
                .first()
                .and_then(|path| path.file_name())
                .unwrap_or_default()
                .to_string_lossy()
        ));
        for world in &worlds {
            ui.horizontal(|ui| {
                ui.label(world.display().to_string());
                if ui.button(self.t("megnyitas")).clicked() {
                    let _ = fs::create_dir_all(world);
                    let _ = open::that(world);
                }
            });
        }
        ui.horizontal(|ui| {
            ui.label("level-seed");
            ui.text_edit_singleline(&mut self.world_seed);
            if ui.button(self.t("mentes")).clicked() {
                let values = BTreeMap::from([("level-seed".into(), self.world_seed.clone())]);
                if let Err(error) = properties::write(
                    &root.join("server.properties"),
                    &values,
                    kind != ServerType::Bedrock,
                ) {
                    self.error = Some(error);
                }
            }
        });
        ui.separator();
        ui.horizontal(|ui| {
            let stopped = !self.servers[index].is_running() && !transfer_busy;
            if ui
                .add_enabled(stopped, egui::Button::new(self.t("vilag_mappa_feltoltes")))
                .clicked()
            {
                if let Some(source) = rfd::FileDialog::new().pick_folder() {
                    self.world_import_confirmation =
                        Some((index, PendingWorldImport::Directory(source)));
                }
            }
            if ui
                .add_enabled(stopped, egui::Button::new(self.t("vilag_zip_feltoltes")))
                .clicked()
            {
                if let Some(archive) = rfd::FileDialog::new()
                    .add_filter("ZIP", &["zip"])
                    .pick_file()
                {
                    self.world_import_confirmation =
                        Some((index, PendingWorldImport::Zip(archive)));
                }
            }
            if ui
                .add_enabled(stopped, egui::Button::new(self.t("vilag_mentes")))
                .clicked()
            {
                self.create_backup(index);
            }
            if ui
                .add_enabled(stopped, egui::Button::new(self.t("vilag_ujra")))
                .clicked()
            {
                self.world_reset_confirmation = Some(index);
            }
            if !stopped {
                ui.label(if transfer_busy {
                    self.t("mc_transfer_busy")
                } else {
                    self.t("elobb_alljon_le")
                });
            }
        });
    }

    pub(super) fn draw_players(&mut self, ui: &mut egui::Ui, index: usize, kind: ServerType) {
        let path = self.servers[index].meta.path.clone();
        let online = self.servers[index].online_players().to_vec();
        let known = self.servers[index]
            .meta
            .value
            .get("jatekosok")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        ui.heading(self.t("online_jatekosok"));
        if known.is_empty() {
            ui.label(self.t("nincs_jatekos"));
        }
        for player in &known {
            if let Some(name) = player.as_str() {
                ui.horizontal(|ui| {
                    ui.label(if online.iter().any(|item| item == name) {
                        "●"
                    } else {
                        "○"
                    });
                    ui.label(name);
                    if kind != ServerType::Bedrock && ui.button(self.t("ban")).clicked() {
                        if let Err(error) = self.servers[index].send_command(&format!("ban {name}"))
                        {
                            self.error = Some(error);
                        }
                    }
                    if kind != ServerType::Bedrock
                        && ui.button(self.t("ipban")).clicked()
                        && let Err(error) =
                            self.servers[index].send_command(&format!("ban-ip {name}"))
                    {
                        self.error = Some(error);
                    }
                    if ui.button(self.t("op")).clicked() {
                        if let Err(error) = self.servers[index].send_command(&format!("op {name}"))
                        {
                            self.error = Some(error);
                        }
                    }
                    if kind != ServerType::Bedrock && ui.button(self.t("adat_torles")).clicked() {
                        self.player_delete_confirmation = Some((index, name.to_owned()));
                    }
                });
            }
        }
        ui.separator();
        let whitelist_name = if kind == ServerType::Bedrock {
            "allowlist.json"
        } else {
            "whitelist.json"
        };
        let mut whitelist = read_json_array(&path.join(whitelist_name));
        ui.heading(self.t("whitelist_kezeles"));
        let key = if kind == ServerType::Bedrock {
            "allow-list"
        } else {
            "white-list"
        };
        let mut enabled =
            properties::read(&path.join("server.properties"), kind != ServerType::Bedrock)
                .ok()
                .and_then(|values| values.get(key).cloned())
                .is_some_and(|value| value.eq_ignore_ascii_case("true"));
        if ui.checkbox(&mut enabled, self.t("whitelist_be")).changed() {
            let mut values = BTreeMap::from([(key.to_owned(), enabled.to_string())]);
            if kind != ServerType::Bedrock {
                values.insert("enforce-whitelist".into(), enabled.to_string());
            }
            if let Err(error) = properties::write(
                &path.join("server.properties"),
                &values,
                kind != ServerType::Bedrock,
            ) {
                self.error = Some(error);
            } else if self.servers[index].is_running() {
                let command = if enabled { "on" } else { "off" };
                let prefix = if kind == ServerType::Bedrock {
                    "allowlist"
                } else {
                    "whitelist"
                };
                let _ = self.servers[index].send_command(&format!("{prefix} {command}"));
            }
        }
        for entry in &whitelist {
            let name = entry.get("name").and_then(Value::as_str).unwrap_or("");
            if !name.is_empty() {
                ui.horizontal(|ui| {
                    ui.label(name);
                    if ui.button(self.t("eltavolitas")).clicked() {
                        self.selected_player = name.to_owned();
                    }
                });
            }
        }
        if !self.selected_player.is_empty() {
            ui.horizontal(|ui| {
                ui.label(format!(
                    "{}: {}",
                    self.t("eltavolitas"),
                    self.selected_player
                ));
                if ui.button(self.t("eltavolitas")).clicked() {
                    if self.servers[index].is_running() {
                        let prefix = if kind == ServerType::Bedrock {
                            "allowlist"
                        } else {
                            "whitelist"
                        };
                        let _ = self.servers[index]
                            .send_command(&format!("{prefix} remove {}", self.selected_player));
                    } else {
                        whitelist.retain(|entry| {
                            entry
                                .get("name")
                                .and_then(Value::as_str)
                                .is_none_or(|name| name != self.selected_player)
                        });
                        if let Err(error) = write_json_array(&path.join(whitelist_name), &whitelist)
                        {
                            self.error = Some(error);
                        }
                    }
                    self.selected_player.clear();
                }
                if ui.button(self.t("megse")).clicked() {
                    self.selected_player.clear();
                }
            });
        }
        ui.horizontal(|ui| {
            ui.text_edit_singleline(&mut self.player_input);
            if ui.button(self.t("hozzaadas")).clicked() {
                let name = self.player_input.trim().to_owned();
                let valid = if kind == ServerType::Bedrock {
                    !name.is_empty()
                        && name.len() <= 32
                        && name.chars().all(|ch| ch.is_alphanumeric() || ch == ' ')
                } else {
                    !name.is_empty()
                        && name.len() <= 16
                        && name
                            .chars()
                            .all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
                };
                if !valid {
                    self.error = Some(self.t("hibas_nev"));
                } else {
                    self.add_player(index, name);
                    self.player_input.clear();
                }
            }
        });
    }

    pub(super) fn draw_backups(&mut self, ui: &mut egui::Ui, index: usize, _kind: ServerType) {
        ui.heading(self.t("backup_title"));
        ui.label(self.t("backup_tip"));
        let enabled_label = self.t("backup_enabled");
        ui.checkbox(&mut self.backup_enabled, enabled_label);
        ui.horizontal(|ui| {
            ui.label(self.t("backup_location"));
            ui.text_edit_singleline(&mut self.backup_path);
            if ui.button(self.t("backup_browse")).clicked()
                && let Some(path) = rfd::FileDialog::new().pick_folder()
            {
                self.backup_path = path.display().to_string();
            }
        });
        let startup_label = self.t("backup_startup");
        ui.checkbox(&mut self.backup_start, startup_label);
        ui.horizontal(|ui| {
            ui.label(self.t("backup_interval"));
            ui.add(
                egui::DragValue::new(&mut self.backup_interval)
                    .range(0..=10080)
                    .suffix(" min"),
            );
            ui.label(self.t("backup_keep"));
            ui.add(egui::DragValue::new(&mut self.backup_keep).range(1..=1000));
            ui.label(self.t("backup_prefix"));
            ui.text_edit_singleline(&mut self.backup_tag);
        });
        ui.horizontal(|ui| {
            if ui.button(self.t("mentes")).clicked() {
                let server = &mut self.servers[index];
                server.meta.value["backup"] = json!({
                    "engedelyezve": self.backup_enabled,
                    "mappa": if self.backup_path.trim().is_empty() {
                        server.meta.path.join("backups").display().to_string()
                    } else {
                        self.backup_path.trim().to_owned()
                    },
                    "indulaskor": self.backup_start,
                    "intervallum": self.backup_interval,
                    "megtart": self.backup_keep.max(1),
                    "elo_tag": if self.backup_tag.trim().is_empty() { "backup" } else { self.backup_tag.trim() }
                });
                if let Err(error) = server.meta.save() {
                    self.error = Some(error);
                } else {
                    self.status = self.t("kesz");
                }
            }
            if ui.button(self.t("backup_now")).clicked() {
                self.create_backup(index);
            }
            if ui.button(self.t("backup_open")).clicked() {
                let path = if self.backup_path.is_empty() {
                    self.servers[index].meta.path.join("backups")
                } else {
                    PathBuf::from(&self.backup_path)
                };
                if let Err(error) = fs::create_dir_all(&path) {
                    self.error = Some(format!("Creating backup directory: {error}"));
                } else if let Err(error) = open::that(path) {
                    self.error = Some(format!("Opening backup directory: {error}"));
                }
            }
        });
    }

    pub(super) fn draw_mods(&mut self, ui: &mut egui::Ui, index: usize, subdir: &str) {
        let directory = self.servers[index].meta.path.join(subdir);
        let dropped_files = ui.ctx().input(|input| {
            input
                .raw
                .dropped_files
                .iter()
                .filter_map(|file| file.path.clone())
                .collect::<Vec<_>>()
        });
        if !dropped_files.is_empty()
            && let Err(error) = import_files(&directory, &dropped_files)
        {
            self.error = Some(error);
        }
        ui.heading(if subdir == "mods" {
            self.t("menu_modok")
        } else {
            self.t("menu_pluginek")
        });
        ui.label(self.t("mod_tipp"));
        ui.horizontal(|ui| {
            if ui.button(self.t("import_gomb")).clicked()
                && let Some(files) = rfd::FileDialog::new()
                    .add_filter("JAR", &["jar"])
                    .pick_files()
            {
                if let Err(error) = import_files(&directory, &files) {
                    self.error = Some(error);
                }
            }
            if ui.button(self.t("mappa_megnyitas")).clicked() {
                if let Err(error) = fs::create_dir_all(&directory) {
                    self.error = Some(format!("Creating {}: {error}", directory.display()));
                } else if let Err(error) = open::that(&directory) {
                    self.error = Some(format!("Opening {}: {error}", directory.display()));
                }
            }
        });
        if let Err(error) = fs::create_dir_all(&directory) {
            ui.colored_label(egui::Color32::RED, error.to_string());
            return;
        }
        match fs::read_dir(&directory) {
            Ok(entries) => {
                let mut files = entries
                    .flatten()
                    .map(|entry| entry.path())
                    .filter(|path| {
                        path.is_file()
                            && path.file_name().is_some_and(|name| {
                                let name = name.to_string_lossy().to_ascii_lowercase();
                                name.ends_with(".jar") || name.ends_with(".jar.disabled")
                            })
                    })
                    .collect::<Vec<_>>();
                files.sort_by_key(|path| {
                    path.file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_ascii_lowercase()
                });
                if files.is_empty() {
                    ui.label(self.t("ures_lista"));
                }
                for path in files {
                    let file_name = path
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string();
                    let disabled = file_name.to_ascii_lowercase().ends_with(".jar.disabled");
                    let enabled_name = if disabled {
                        &file_name[..file_name.len() - ".disabled".len()]
                    } else {
                        &file_name
                    };
                    ui.horizontal(|ui| {
                        ui.label(enabled_name);
                        if disabled {
                            if ui.button(self.t("bekapcsol")).clicked() {
                                let new_path = path.with_file_name(enabled_name);
                                if let Err(error) = fs::rename(&path, new_path) {
                                    self.error = Some(format!("Enabling file: {error}"));
                                }
                            }
                        } else if ui.button(self.t("kikapcsol")).clicked()
                            && let Err(error) = fs::rename(
                                &path,
                                path.with_file_name(format!("{file_name}.disabled")),
                            )
                        {
                            self.error = Some(format!("Disabling file: {error}"));
                        }
                        if ui.button(self.t("torles")).clicked() {
                            self.mod_delete_confirmation = Some(path.clone());
                        }
                    });
                }
            }
            Err(error) => self.error = Some(format!("Reading {}: {error}", directory.display())),
        }
    }

    pub(super) fn draw_server_settings(
        &mut self,
        ui: &mut egui::Ui,
        index: usize,
        kind: ServerType,
    ) {
        let running = self.servers[index].is_running();
        let transfer_busy = self.transfer_source.as_ref() == Some(&self.servers[index].meta.path);
        ui.heading(self.t("menu_beallitasok"));
        if kind == ServerType::Pumpkin {
            ui.label(self.t("pumpkin_nem_elerheto"));
            let config_path = self.servers[index].meta.path.join("pumpkin.toml");
            if !config_path.is_file() {
                ui.label(self.t("pumpkin_nincs_toml"));
            }
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut self.pumpkin_config)
                        .desired_rows(22)
                        .code_editor(),
                );
            });
            if ui
                .add_enabled(
                    !running && config_path.is_file(),
                    egui::Button::new(self.t("mentes")),
                )
                .clicked()
            {
                match fs::write(config_path, &self.pumpkin_config) {
                    Ok(()) => self.status = self.t("kesz"),
                    Err(error) => self.error = Some(format!("Writing pumpkin.toml: {error}")),
                }
            }
            return;
        }
        ui.horizontal(|ui| {
            ui.label(self.t("nev"));
            ui.text_edit_singleline(&mut self.server_name_edit);
            if kind.java() {
                ui.label(self.t("ram"));
                ui.text_edit_singleline(&mut self.ram_edit);
                ui.label("Java");
                ui.text_edit_singleline(&mut self.java_edit);
            }
            if ui.button(self.t("mentes")).clicked() {
                let ram_error = self.t("hiba");
                let java_error = self.t("hiba");
                let server = &mut self.servers[index];
                server.meta.set(
                    "nev",
                    Value::String(self.server_name_edit.trim().to_owned()),
                );
                if kind.java() {
                    match self.ram_edit.parse::<u64>() {
                        Ok(ram) if (512..=262144).contains(&ram) => {
                            server.meta.set("ram", Value::from(ram))
                        }
                        _ => self.error = Some(ram_error),
                    }
                    match self.java_edit.parse::<u32>() {
                        Ok(java) if (8..=100).contains(&java) => {
                            server.meta.set("java", Value::from(java))
                        }
                        _ => self.error = Some(java_error),
                    }
                }
                if let Err(error) = server.meta.save() {
                    self.error = Some(error);
                }
            }
        });
        ui.separator();
        ui.horizontal(|ui| {
            ui.heading(self.t("server_properties"));
            if ui.button(self.t("frissites")).clicked() {
                self.properties_map = properties::read(
                    &self.servers[index].meta.path.join("server.properties"),
                    kind != ServerType::Bedrock,
                )
                .unwrap_or_default();
                self.property_edits = self.properties_map.clone();
            }
            if ui.button(self.t("mentes")).clicked() {
                match properties::write(
                    &self.servers[index].meta.path.join("server.properties"),
                    &self.property_edits,
                    kind != ServerType::Bedrock,
                ) {
                    Ok(()) => {
                        self.properties_map = self.property_edits.clone();
                        self.status = self.t("kesz");
                    }
                    Err(error) => self.error = Some(error),
                }
            }
        });
        egui::ScrollArea::vertical()
            .max_height(300.0)
            .show(ui, |ui| {
                for (key, value) in &mut self.property_edits {
                    ui.horizontal(|ui| {
                        ui.label(key);
                        ui.text_edit_singleline(value);
                    });
                }
            });
        ui.horizontal(|ui| {
            ui.text_edit_singleline(&mut self.property_key_edit);
            ui.text_edit_singleline(&mut self.property_value_edit);
            if ui.button(self.t("hozzaadas")).clicked() {
                if self.property_key_edit.trim().is_empty() {
                    self.error = Some(self.t("hiba"));
                } else {
                    self.property_edits.insert(
                        self.property_key_edit.trim().to_owned(),
                        self.property_value_edit.clone(),
                    );
                    self.property_key_edit.clear();
                    self.property_value_edit.clear();
                }
            }
        });
        ui.separator();
        if ui
            .add_enabled(
                !running && !transfer_busy && !self.create_loading && !self.update_checking,
                egui::Button::new(self.t("jar_update_search")),
            )
            .clicked()
        {
            self.check_update(index);
        }
        let transferable = matches!(
            kind,
            ServerType::Vanilla
                | ServerType::Paper
                | ServerType::Purpur
                | ServerType::Fabric
                | ServerType::Forge
                | ServerType::Neoforge
                | ServerType::Bedrock
        );
        if transferable {
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(
                        !running && !transfer_busy && !self.transfer_loading,
                        egui::Button::new(self.t("mc_update_check")),
                    )
                    .clicked()
                {
                    self.request_transfer_versions(kind);
                }
                if self.transfer_loading {
                    ui.spinner();
                    ui.label(self.t("verzio_betoltes"));
                } else if !self.transfer_versions.is_empty() {
                    egui::ComboBox::from_id_salt("transfer-version")
                        .selected_text(&self.transfer_version)
                        .show_ui(ui, |ui| {
                            for version in &self.transfer_versions {
                                ui.selectable_value(
                                    &mut self.transfer_version,
                                    version.clone(),
                                    version,
                                );
                            }
                        });
                    if ui
                        .add_enabled(
                            !running && !transfer_busy && !self.transfer_version.is_empty(),
                            egui::Button::new(i18n::format(
                                &self.language,
                                "mc_transfer_button",
                                &[("verzio", &self.transfer_version)],
                            )),
                        )
                        .clicked()
                    {
                        self.transfer_confirmation = Some((index, self.transfer_version.clone()));
                    }
                }
            });
        }
        ui.separator();
        if ui
            .add_enabled(
                !running && !transfer_busy,
                egui::Button::new(self.t("szerver_torlese")),
            )
            .clicked()
        {
            self.delete_confirmation = true;
        }
        if self.delete_confirmation {
            ui.colored_label(egui::Color32::RED, self.t("torles_kerdes"));
            ui.horizontal(|ui| {
                if ui.button(self.t("torles")).clicked() {
                    let stopped = self.servers[index]
                        .stop_playit()
                        .and_then(|()| self.servers[index].stop_pinggy(true));
                    if let Err(error) = stopped {
                        self.error = Some(error);
                    } else {
                        match fs::remove_dir_all(&self.servers[index].meta.path) {
                            Ok(()) => {
                                self.delete_confirmation = false;
                                self.selected = None;
                                self.reload_servers();
                            }
                            Err(error) => {
                                self.error = Some(format!("Deleting server: {error}"));
                            }
                        }
                    }
                }
                if ui.button(self.t("megse")).clicked() {
                    self.delete_confirmation = false;
                }
            });
        }
    }
}

fn properties_form(ui: &mut egui::Ui, values: &mut BTreeMap<String, String>) {
    egui::Grid::new("properties-grid")
        .striped(true)
        .num_columns(2)
        .show(ui, |ui| {
            for (key, value) in values {
                ui.label(key);
                ui.text_edit_singleline(value);
                ui.end_row();
            }
        });
}

fn read_json_array(path: &Path) -> Vec<Value> {
    match fs::read_to_string(path) {
        Ok(text) => serde_json::from_str::<Value>(&text)
            .ok()
            .and_then(|value| value.as_array().cloned())
            .unwrap_or_default(),
        Err(_) => Vec::new(),
    }
}

fn write_json_array(path: &Path, values: &[Value]) -> Result<(), String> {
    fs::write(
        path,
        serde_json::to_vec_pretty(&Value::Array(values.to_vec())).map_err(|e| e.to_string())?,
    )
    .map_err(|e| format!("Writing {}: {e}", path.display()))
}

pub(super) fn find_world(root: &Path, kind: ServerType) -> Option<PathBuf> {
    let marker = if kind == ServerType::Bedrock {
        "levelname.txt"
    } else {
        "level.dat"
    };
    if root.join(marker).exists() {
        return Some(root.to_path_buf());
    }
    let entries = fs::read_dir(root).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if fs::symlink_metadata(&path)
            .is_ok_and(|metadata| metadata.is_dir() && !metadata.file_type().is_symlink())
            && let Some(found) = find_world(&path, kind)
        {
            return Some(found);
        }
    }
    None
}

pub(super) fn install_world(server: &Path, kind: ServerType, source: &Path) -> Result<(), String> {
    let meta = ServerMeta::load(server)?;
    if meta.kind() != Some(kind) {
        return Err("The selected world type does not match this server.".into());
    }
    let worlds = backup::world_directories(server, kind)?;
    for existing in worlds {
        if existing.exists() {
            fs::remove_dir_all(&existing)
                .map_err(|e| format!("Removing existing world {}: {e}", existing.display()))?;
        }
    }
    let target = backup::world_directories(server, kind)?
        .first()
        .cloned()
        .ok_or_else(|| "World directory is unavailable.".to_owned())?;
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Creating world directory: {e}"))?;
    }
    copy_tree(source, &target)
}

pub(super) fn import_world_zip(
    server: &Path,
    kind: ServerType,
    archive: &Path,
) -> Result<(), String> {
    let temporary = server.join(format!(
        "_import_tmp_{}",
        chrono::Local::now().format("%Y%m%d%H%M%S%3f")
    ));
    if temporary.exists() {
        fs::remove_dir_all(&temporary)
            .map_err(|e| format!("Removing previous import directory: {e}"))?;
    }
    fs::create_dir_all(&temporary).map_err(|e| format!("Creating import directory: {e}"))?;
    let extracted = cubiclantern_core::downloads::extract_zip(archive, &temporary);
    let result = extracted.and_then(|()| {
        let source = find_world(&temporary, kind)
            .ok_or_else(|| "No Minecraft world was found in the ZIP file.".to_owned())?;
        install_world(server, kind, &source)
    });
    let _ = fs::remove_dir_all(&temporary);
    result
}

fn copy_tree(source: &Path, destination: &Path) -> Result<(), String> {
    fs::create_dir_all(destination)
        .map_err(|e| format!("Creating {}: {e}", destination.display()))?;
    for entry in fs::read_dir(source).map_err(|e| format!("Reading {}: {e}", source.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let from = entry.path();
        let to = destination.join(entry.file_name());
        let metadata = fs::symlink_metadata(&from)
            .map_err(|e| format!("Inspecting {}: {e}", from.display()))?;
        if metadata.file_type().is_symlink() {
            continue;
        }
        if metadata.is_dir() {
            copy_tree(&from, &to)?;
        } else if metadata.is_file() {
            fs::copy(&from, &to).map_err(|e| format!("Copying {}: {e}", from.display()))?;
        }
    }
    Ok(())
}

fn import_files(destination: &Path, files: &[PathBuf]) -> Result<(), String> {
    fs::create_dir_all(destination)
        .map_err(|e| format!("Creating {}: {e}", destination.display()))?;
    for file in files {
        if file
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("jar"))
        {
            let name = file.file_name().ok_or("Selected file has no filename.")?;
            fs::copy(file, destination.join(name))
                .map_err(|e| format!("Importing {}: {e}", file.display()))?;
        }
    }
    Ok(())
}
