// Resolution order of config file:
//   1. the CLIPBOARD_REDACTOR_CONFIG environment variable
//   2. the OS-standard config directory


use directories::ProjectDirs;
use serde::Deserialize;
use std::{env, fs, io::{self, Write}, path::PathBuf};

const DEFAULT_CONFIG: &str = include_str!("../assets/default_config.toml");

// For macos
const QUALIFIER: &str = "io.github";
const ORGANIZATION: &str = "larwive";
const APP_NAME: &str = "clipboard-redactor";

const ENV_OVERRIDE: &str = "CLIPBOARD_REDACTOR_CONFIG";
const CONFIG_FILE_NAME: &str = "config.toml";

// Returns the config directory.
pub fn config_dir() -> io::Result<PathBuf> {
    let file = config_file()?;
    Ok(file.parent().map(PathBuf::from).unwrap_or_default())
}

pub fn config_file() -> io::Result<PathBuf> {
    if let Some(p) = env::var_os(ENV_OVERRIDE).filter(|p| !p.is_empty()) {
        let p = PathBuf::from(p);
        // Accept either a toml file or a directory.
        let p = if p.extension().is_some_and(|e| e == "toml") {
            p
        } else {
            p.join(CONFIG_FILE_NAME)
        };
        return std::path::absolute(p);
    }
    let dirs = ProjectDirs::from(QUALIFIER, ORGANIZATION, APP_NAME).ok_or_else(|| {
        io::Error::new(io::ErrorKind::NotFound, "could not determine a home directory")
    })?;
    Ok(dirs.config_dir().join(CONFIG_FILE_NAME))
}

pub fn load() -> Config {
    let Ok(path) = config_file() else { return Config::default() };
    match fs::read_to_string(&path) {
        Ok(text) => toml::from_str(&text).unwrap_or_else(|e| {
            tracing::error!("invalid config {}: {e}", path.display());
            Config::default()
        }),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            if let Err(e) = write_default_config(&path) {
                tracing::error!("cannot create default config {}: {e}", path.display());
            }
            toml::from_str(DEFAULT_CONFIG).unwrap_or_default()
        }
        Err(e) => {
            tracing::error!("cannot read {}: {e}", path.display());
            Config::default()
        }
    }
}

// Opens the config folder in file manager.
pub fn open_config_folder() {
    if let (Ok(dir), Ok(file)) = (config_dir(), config_file()) {
        if let Err(e) = write_default_config(&file) {
            tracing::error!("cannot create {}: {e}", file.display());
        }
        if let Err(e) = open::that_detached(&dir) {
            tracing::error!("could not open {}: {e}", dir.display());
        }
    }
}

pub fn handle_cli_args() -> bool {
    if env::args().any(|a| a == "--config-path") {
        match config_file() {
            Ok(path) => println!("{}", path.display()),
            Err(e) => eprintln!("No config directory: {e}"),
        }
        return true;
    }
    false
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleConfig {
    pub name: String,
    pub pattern: String,
    pub replace: String,
    #[serde(default)]
    pub disabled: bool,
    #[serde(default)]
    pub literal: bool,
    #[serde(default)]
    pub ignore_case: bool,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Config {
    pub version: u32,
    pub rules: Vec<RuleConfig>,
}


fn write_default_config(path: &std::path::Path) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let mut opts = fs::OpenOptions::new();
    opts.write(true).create_new(true); // Fails if it already exists.
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }

    match opts.open(path) {
        Ok(mut f) => f.write_all(DEFAULT_CONFIG.as_bytes()),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Ok(()),
        Err(e) => Err(e),
    }
}