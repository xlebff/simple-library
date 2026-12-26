use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// Structure for TOML configs
#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub books_dir: PathBuf
}

/// Default configs creation
impl Default for Config {
    fn default() -> Self {
        let books_dir = dirs::home_dir()
            .expect("Home dir not found!")
            .join("Books");

        Self { books_dir }
    }
}

impl Config {
    /// Returns path to config file
    /// Must be ~/.config/simple-library/config.toml
    fn config_path() -> PathBuf {
        dirs::config_dir()
            .expect("Config dir not found!")
            .join("simple-library")
            .join("config.toml")
    }

    /// Tryes to load config file 
    /// If file not found - creates it
    pub fn load_or_create_from(path: &Path) -> 
        Result<Self, Box<dyn std::error::Error>> {
        
        if !path.exists() {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }

            let default_config = Self::default();
            let toml_string = toml::to_string_pretty(&default_config)?;
            fs::write(&path, toml_string)?;

            return Ok(default_config);
        }

        let content = fs::read_to_string(&path)?;
        let config: Config = toml::from_str(&content)?;

        Ok(config)
    }

    /// Loads config file from default folder
    pub fn load_or_create() -> Result<Self, Box<dyn std::error::Error>> {
        Self::load_or_create_from(&Self::config_path())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn creates_default_config_when_missing() {
        let dir = tempdir().unwrap();
        let cfg_path = dir.path().join("config.toml");

        let cfg = Config::load_or_create_from(&cfg_path).unwrap();

        assert!(cfg_path.exists());
        assert_eq!(cfg.books_dir, Config::default().books_dir);
    }

    #[test]
    fn reads_existing_config() {
        let dir = tempdir().unwrap();
        let cfg_path = dir.path().join("config.toml");
        fs::write(&cfg_path, r#"books_dir = "/custom/library""#).unwrap();

        let cfg = Config::load_or_create_from(&cfg_path).unwrap();

        assert_eq!(cfg.books_dir, PathBuf::from("/custom/library"));
    }
}
