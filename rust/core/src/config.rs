use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct AppPaths {
    pub data: PathBuf,
    pub servers: PathBuf,
    pub java: PathBuf,
    pub playit: PathBuf,
    pub pinggy: PathBuf,
    pub config: PathBuf,
}

impl AppPaths {
    pub fn discover() -> Result<Self, String> {
        #[cfg(target_os = "windows")]
        let data = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .or_else(dirs::config_dir)
            .ok_or_else(|| "Could not locate the Windows application data directory.".to_owned())?
            .join("CubicLantern");

        #[cfg(not(target_os = "windows"))]
        let data = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| dirs::home_dir().map(|home| home.join(".local/share")))
            .ok_or_else(|| "Could not locate the Linux data directory.".to_owned())?
            .join("CubicLantern");

        let paths = Self {
            servers: data.join("servers"),
            java: data.join("java"),
            playit: data.join("playit"),
            pinggy: data.join("pinggy"),
            config: data.join("config.json"),
            data,
        };
        paths.migrate_legacy()?;
        paths.create_directories()?;
        Ok(paths)
    }

    fn migrate_legacy(&self) -> Result<(), String> {
        #[cfg(target_os = "windows")]
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .or_else(dirs::config_dir);
        #[cfg(not(target_os = "windows"))]
        let base = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(dirs::data_dir);

        let Some(base) = base else {
            return Ok(());
        };
        let old = base.join("MinecraftServerMaker");
        if !old.is_dir() || old == self.data {
            return Ok(());
        }
        if !self.data.exists() {
            fs::rename(&old, &self.data).map_err(|e| format!("Migrating old data: {e}"))?;
            return Ok(());
        }
        merge_missing(&old, &self.data)?;
        if fs::read_dir(&old)
            .map_err(|e| format!("Reading old data directory: {e}"))?
            .next()
            .is_none()
        {
            fs::remove_dir(old).map_err(|e| format!("Removing old data directory: {e}"))?;
        }
        Ok(())
    }

    fn create_directories(&self) -> Result<(), String> {
        for path in [
            &self.data,
            &self.servers,
            &self.java,
            &self.playit,
            &self.pinggy,
        ] {
            fs::create_dir_all(path).map_err(|e| format!("Creating {}: {e}", path.display()))?;
        }
        Ok(())
    }

    pub fn servers_in(&self) -> Result<Vec<PathBuf>, String> {
        let mut servers = fs::read_dir(&self.servers)
            .map_err(|e| format!("Reading server directory: {e}"))?
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.is_dir() && path.join("mcmaker.json").is_file())
            .collect::<Vec<_>>();
        servers.sort();
        Ok(servers)
    }
}

fn merge_missing(source: &Path, destination: &Path) -> Result<(), String> {
    for entry in fs::read_dir(source).map_err(|e| format!("Reading {}: {e}", source.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let from = entry.path();
        let to = destination.join(entry.file_name());
        if !to.exists() {
            fs::rename(&from, &to).map_err(|e| format!("Migrating {}: {e}", from.display()))?;
        } else if from.is_dir() && to.is_dir() {
            merge_missing(&from, &to)?;
            if fs::read_dir(&from)
                .map_err(|e| format!("Reading {}: {e}", from.display()))?
                .next()
                .is_none()
            {
                fs::remove_dir(from).map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(())
}
