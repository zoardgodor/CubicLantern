use chrono::Local;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ServerType {
    Vanilla,
    Paper,
    Purpur,
    Fabric,
    Forge,
    Neoforge,
    Bedrock,
    Pumpkin,
}

impl ServerType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Vanilla => "vanilla",
            Self::Paper => "paper",
            Self::Purpur => "purpur",
            Self::Fabric => "fabric",
            Self::Forge => "forge",
            Self::Neoforge => "neoforge",
            Self::Bedrock => "bedrock",
            Self::Pumpkin => "pumpkin",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Vanilla => "Vanilla",
            Self::Paper => "Paper",
            Self::Purpur => "Purpur",
            Self::Fabric => "Fabric",
            Self::Forge => "Forge",
            Self::Neoforge => "NeoForge",
            Self::Bedrock => "Bedrock",
            Self::Pumpkin => "PumpkinMC",
        }
    }

    pub fn java(self) -> bool {
        matches!(
            self,
            Self::Vanilla
                | Self::Paper
                | Self::Purpur
                | Self::Fabric
                | Self::Forge
                | Self::Neoforge
        )
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "vanilla" => Some(Self::Vanilla),
            "paper" => Some(Self::Paper),
            "purpur" => Some(Self::Purpur),
            "fabric" => Some(Self::Fabric),
            "forge" => Some(Self::Forge),
            "neoforge" => Some(Self::Neoforge),
            "bedrock" => Some(Self::Bedrock),
            "pumpkin" => Some(Self::Pumpkin),
            _ => None,
        }
    }

    pub fn all() -> &'static [Self] {
        &[
            Self::Vanilla,
            Self::Paper,
            Self::Purpur,
            Self::Fabric,
            Self::Forge,
            Self::Neoforge,
            Self::Bedrock,
            Self::Pumpkin,
        ]
    }
}

#[derive(Clone, Debug)]
pub struct ServerMeta {
    pub path: PathBuf,
    pub value: Value,
}

impl ServerMeta {
    pub fn load(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref().to_path_buf();
        let text = fs::read_to_string(path.join("mcmaker.json"))
            .map_err(|e| format!("Reading server metadata: {e}"))?;
        let mut value: Value =
            serde_json::from_str(&text).map_err(|e| format!("Parsing server metadata: {e}"))?;
        let obj = value
            .as_object_mut()
            .ok_or_else(|| "Server metadata must be a JSON object.".to_owned())?;
        let bedrock = obj.get("tipus").and_then(Value::as_str) == Some("bedrock");
        let default_port = if bedrock { 19132 } else { 25565 };
        obj.entry("alagut")
            .or_insert_with(|| Value::String("off".into()));
        obj.entry("pinggy").or_insert_with(|| {
            serde_json::json!([
                {"engedelyezve": true, "tipus": if bedrock {"udp"} else {"tcp"}, "port": default_port, "jelszo": ""},
                {"engedelyezve": false, "tipus": "udp", "port": 19132, "jelszo": ""},
                {"engedelyezve": false, "tipus": "http", "port": 8000, "jelszo": ""}
            ])
        });
        if let Some(tunnels) = obj.get_mut("pinggy").and_then(Value::as_array_mut) {
            for tunnel in tunnels {
                if tunnel.get("tipus").and_then(Value::as_str) == Some("udp")
                    && tunnel.get("port").and_then(Value::as_i64) == Some(25565)
                {
                    tunnel["port"] = Value::from(19132);
                }
            }
        }
        obj.entry("pinggyertesites").or_insert(Value::Bool(true));
        let players = obj
            .entry("jatekosok")
            .or_insert_with(|| Value::Array(Vec::new()));
        if !players.is_array() {
            *players = Value::Array(Vec::new());
        }
        if let Some(list) = players.as_array_mut() {
            list.retain(|name| name.as_str().is_some_and(|s| !s.trim().is_empty()));
            for name in list.iter_mut() {
                if let Some(s) = name.as_str() {
                    *name = Value::String(s.trim().to_owned());
                }
            }
            if let Ok(cache) = fs::read_to_string(path.join("usercache.json"))
                && let Ok(cache) = serde_json::from_str::<Value>(&cache)
                && let Some(entries) = cache.as_array()
            {
                for entry in entries {
                    if let Some(name) = entry.get("name").and_then(Value::as_str) {
                        let name = name.trim();
                        if !name.is_empty()
                            && !list.iter().any(|known| known.as_str() == Some(name))
                        {
                            list.push(Value::String(name.to_owned()));
                        }
                    }
                }
            }
        }
        if !obj.get("backup").is_some_and(Value::is_object) {
            obj.insert("backup".to_owned(), Value::Object(Map::new()));
        }
        let backup = obj
            .get_mut("backup")
            .and_then(Value::as_object_mut)
            .unwrap();
        backup.entry("engedelyezve").or_insert(Value::Bool(true));
        backup
            .entry("mappa")
            .or_insert_with(|| Value::String(path.join("backups").to_string_lossy().into_owned()));
        backup.entry("indulaskor").or_insert(Value::Bool(true));
        backup.entry("intervallum").or_insert(Value::from(30));
        backup.entry("megtart").or_insert(Value::from(10));
        backup
            .entry("elo_tag")
            .or_insert(Value::String("backup".into()));
        Ok(Self { path, value })
    }

    pub fn new(name: &str, kind: ServerType, version: &str, ram_mb: u64) -> Self {
        let now = Local::now().format("%Y-%m-%dT%H:%M:%S").to_string();
        let default_port = if kind == ServerType::Bedrock {
            19132
        } else {
            25565
        };
        let value = serde_json::json!({
            "nev": name,
            "tipus": kind.as_str(),
            "verzio": version,
            "ram": ram_mb,
            "java": 0,
            "fajl": "",
            "playitcim": "",
            "alagut": "off",
            "pinggy": [
                {"engedelyezve": true, "tipus": if kind == ServerType::Bedrock {"udp"} else {"tcp"}, "port": default_port, "jelszo": ""},
                {"engedelyezve": false, "tipus": "udp", "port": 19132, "jelszo": ""},
                {"engedelyezve": false, "tipus": "http", "port": 8000, "jelszo": ""}
            ],
            "letrehozva": now
        });
        Self {
            path: PathBuf::new(),
            value,
        }
    }

    pub fn save(&self) -> Result<(), String> {
        let destination = self.path.join("mcmaker.json");
        let temporary = self.path.join("mcmaker.json.tmp");
        let serialized = serde_json::to_vec_pretty(&self.value)
            .map_err(|e| format!("Serializing server metadata: {e}"))?;
        fs::write(&temporary, serialized).map_err(|e| format!("Writing metadata: {e}"))?;
        fs::rename(&temporary, &destination).map_err(|e| format!("Replacing metadata file: {e}"))
    }

    pub fn name(&self) -> &str {
        self.value
            .get("nev")
            .and_then(Value::as_str)
            .unwrap_or("Unnamed")
    }

    pub fn kind(&self) -> Option<ServerType> {
        self.value
            .get("tipus")
            .and_then(Value::as_str)
            .and_then(ServerType::from_str)
    }

    pub fn version(&self) -> &str {
        self.value
            .get("verzio")
            .and_then(Value::as_str)
            .unwrap_or("")
    }

    pub fn set(&mut self, key: &str, value: Value) {
        self.value[key] = value;
    }
}
