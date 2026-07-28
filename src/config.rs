use std::{
    fs::{self, read_to_string},
    path::PathBuf,
};

use directories::BaseDirs;
use serde::Deserialize;

use crate::errors::{ConfigError, LogoError};

#[derive(Deserialize, Debug)]
pub struct Config {
    layout: Layout,
    options: Options,
}

impl Config {
    pub fn load() -> Result<Self, ConfigError> {
        let config_dirs = BaseDirs::new().ok_or(ConfigError::DirError)?;
        let config_dir = config_dirs.config_dir();
        let mut config_path = PathBuf::new();
        config_path.push(config_dir);
        config_path.push("dynofetch/config.toml");
        if !config_path.exists() {
            return Err(ConfigError::DirError);
        }
        println!("{config_path:?}");
        assert!(config_path.exists());

        let config_text = fs::read_to_string(config_path)?;
        let config = toml::from_str::<Config>(&config_text)?;
        Ok(config)
    }
}

#[derive(Deserialize, Debug)]
struct Layout {
    show_logo: bool,
    static_items: Vec<StaticItem>,
    dynamic_items: Vec<DynamicItem>,
}

#[derive(Deserialize, Debug)]
struct Options {
    color: String,
    refresh_rate: u16,
}

#[derive(Deserialize, Debug)]
enum StaticItem {
    Distro,
    Kernel,
    Shell,
    DE,
}

#[derive(Deserialize, Debug)]
enum DynamicItem {
    Time,
    CPULoad,
    Uptime,
    Network,
}

#[derive(Debug)]
pub struct Logo {
    logo: Vec<String>,
}

impl Logo {
    pub fn load() -> Result<Self, LogoError> {
        let config_dirs = BaseDirs::new().ok_or(LogoError::DirError)?;
        let config_dir = config_dirs.config_dir();
        let mut logo_path = PathBuf::new();
        logo_path.push(config_dir);
        logo_path.push("dynofetch/logo.txt");
        if !logo_path.exists() {
            return Err(LogoError::DirError);
        }
        let logo_text = fs::read_to_string(logo_path)?;
        let logo_frames = logo_text
            .split("===FRAME===")
            .map(|s| s.to_string())
            .collect::<Vec<String>>();
        Ok(Self { logo: logo_frames })
    }
}

#[cfg(test)]
mod tests {
    use std::{
        fs::{self, read_to_string},
        path::PathBuf,
    };

    use super::*;
    use directories::BaseDirs;

    #[test]
    fn test_base_dirs() {
        assert!(BaseDirs::new().is_some())
    }

    #[test]
    fn test_config() {
        let config_dirs = BaseDirs::new().unwrap();
        let config_dir = config_dirs.config_dir();
        let mut config_path = PathBuf::new();
        config_path.push(config_dir);
        config_path.push("dynofetch/config.toml");
        if config_path.exists() {
            println!("config exists")
        } else {
            println!("no config file")
        }
        println!("{config_path:?}");
        assert!(config_path.exists());

        let config_text = read_to_string(config_path);
        assert!(config_text.is_ok());
        let config_text = config_text.unwrap();
        let config = toml::from_str::<Config>(&config_text);
        println!("{config:?}");
    }

    #[test]
    fn test_logo() {
        let logo = Logo::load();
        assert!(logo.is_ok());
        for frame in logo.unwrap().logo {
            print!("{frame}");
        }
    }
}
