use crate::models::{Database, GlobalConfig};
use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

fn find_local_project_file() -> Option<PathBuf> {
    let current_dir = env::current_dir().ok()?;
    let mut dir: &Path = &current_dir;
    loop {
        let candidate = dir.join(".kanso.json");
        if candidate.is_file() {
            return Some(candidate);
        }
        match dir.parent() {
            Some(parent) => dir = parent,
            None => break,
        }
    }
    None
}

/// Resolves the database path, preferring a local `.kanso.json` over the global store.
pub fn db_path() -> io::Result<PathBuf> {
    if let Some(local_path) = find_local_project_file() {
        return Ok(local_path);
    }

    let mut dir = dirs::data_local_dir().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "No se encontró el directorio local de datos",
        )
    })?;
    dir.push("kanso");
    fs::create_dir_all(&dir)?;
    dir.push("db.json");
    Ok(dir)
}

pub fn is_local_project() -> bool {
    find_local_project_file().is_some()
}

pub fn load_db() -> io::Result<Database> {
    let path = db_path()?;
    if !path.exists() {
        let db = Database::default();
        save_db(&db)?;
        return Ok(db);
    }

    let content = fs::read_to_string(path)?;
    let db = serde_json::from_str(&content)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    Ok(db)
}

pub fn save_db(db: &Database) -> io::Result<()> {
    let path = db_path()?;
    let json = serde_json::to_string_pretty(db)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    fs::write(path, json)?;
    Ok(())
}

fn config_path() -> io::Result<PathBuf> {
    let mut dir = dirs::config_dir()
        .or_else(dirs::data_local_dir)
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "No se encontró el directorio de configuración",
            )
        })?;
    dir.push("kanso");
    fs::create_dir_all(&dir)?;
    dir.push("config.json");
    Ok(dir)
}

pub fn load_config() -> GlobalConfig {
    let Ok(path) = config_path() else {
        return GlobalConfig::default();
    };
    if !path.exists() {
        return GlobalConfig::default();
    }
    fs::read_to_string(path)
        .ok()
        .and_then(|c| serde_json::from_str(&c).ok())
        .unwrap_or_default()
}

pub fn save_config(cfg: &GlobalConfig) -> io::Result<()> {
    let path = config_path()?;
    let json = serde_json::to_string_pretty(cfg)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    fs::write(path, json)?;
    Ok(())
}
