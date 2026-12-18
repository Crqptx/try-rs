use crate::tui::Theme;
use crate::utils::{expand_path, normalize_name_separator};
use serde::Deserialize;
use serde::Serialize;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

fn deserialize_tries_paths<'de, D>(deserializer: D) -> Result<Option<Vec<String>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Raw {
        List(Vec<String>),
        Single(String),
    }
    match Option::<Raw>::deserialize(deserializer)? {
        Some(Raw::List(v)) => Ok(Some(
            v.into_iter()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect(),
        )),
        Some(Raw::Single(s)) => {
            let v: Vec<String> = s
                .split(',')
                .map(|x| x.trim().to_string())
                .filter(|x| !x.is_empty())
                .collect();
            Ok(if v.is_empty() { None } else { Some(v) })
        }
        None => Ok(None),
    }
}

#[derive(Deserialize, Serialize, Clone)]
pub struct Config {
    #[serde(default, deserialize_with = "deserialize_tries_paths")]
    pub tries_paths: Option<Vec<String>>,
    pub tries_path: Option<String>,
    pub theme: Option<String>,
    pub editor: Option<String>,
    pub apply_date_prefix: Option<bool>,
    pub date_prefix_format: Option<String>,
    pub name_separator: Option<String>,
    pub transparent_background: Option<bool>,
    pub show_disk: Option<bool>,
    pub show_preview: Option<bool>,
    pub show_legend: Option<bool>,
    pub show_right_panel: Option<bool>,
    pub right_panel_width: Option<u16>,
}

/// Get the config file name, respecting the `TRY_CONFIG` environment variable.
///
/// Defaults to `"config.toml"` when `TRY_CONFIG` is not set.
pub fn get_file_config_toml_name() -> String {
    std::env::var("TRY_CONFIG").unwrap_or("config.toml".to_string())
}

/// Get the try-rs configuration directory.
///
/// Respects `$TRY_CONFIG_DIR` if set, otherwise falls back to
/// `$XDG_CONFIG_HOME/try-rs` or the platform-specific default.
pub fn get_config_dir() -> PathBuf {
    std::env::var_os("TRY_CONFIG_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| get_base_config_dir().join("try-rs"))
}

/// Returns the base configuration directory.
/// Respects $XDG_CONFIG_HOME on all platforms (including macOS),
/// falling back to the platform-specific default from `dirs::config_dir()`,
/// and finally to `~/.config`.
pub fn get_base_config_dir() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(dirs::config_dir)
        .unwrap_or_else(|| {
            dirs::home_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join(".config")
        })
}

/// Return candidate config file paths in priority order.
///
/// Checks (in order): `$TRY_CONFIG_DIR/<name>`, `$XDG_CONFIG_HOME/try-rs/<name>`,
/// `~/.config/try-rs/<name>`.
fn config_candidates() -> Vec<PathBuf> {
    let config_name = get_file_config_toml_name();
    let mut candidates = Vec::new();

    if let Some(env_dir) = std::env::var_os("TRY_CONFIG_DIR").filter(|v| !v.is_empty()) {
        candidates.push(PathBuf::from(env_dir).join(&config_name));
    }
    let base_dir = get_base_config_dir();
    candidates.push(base_dir.join("try-rs").join(&config_name));
    if let Some(home) = dirs::home_dir() {
        candidates.push(home.join(".config").join("try-rs").join(&config_name));
    }

    candidates
}

/// Find the first existing config file path among the candidates.
fn find_config_path() -> Option<PathBuf> {
    config_candidates().into_iter().find(|p| p.exists())
}

/// Load the configuration from the TOML config file, if it exists and is valid.
pub fn load_file_config_toml_if_exists() -> Option<Config> {
    let path = find_config_path()?;
    let contents = match fs::read_to_string(&path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("warning: could not read config {}: {e}", path.display());
            return None;
        }
    };
    match toml::from_str::<Config>(&contents) {
        Ok(c) => Some(c),
        Err(e) => {
            eprintln!("warning: ignoring invalid config {}: {e}", path.display());
            None
        }
    }
}

/// Aggregated runtime configuration, merging CLI, env, and file sources.
pub struct AppConfig {
    pub tries_dirs: Vec<PathBuf>,
    pub active_tab: usize,
    pub theme: Theme,
    pub editor_cmd: Option<String>,
    pub config_path: Option<PathBuf>,
    pub apply_date_prefix: Option<bool>,
    pub date_prefix_format: Option<String>,
    pub name_separator: Option<String>,
    pub transparent_background: Option<bool>,
    pub show_disk: Option<bool>,
    pub show_preview: Option<bool>,
    pub show_legend: Option<bool>,
    pub show_right_panel: Option<bool>,
    pub right_panel_width: Option<u16>,
}

/// Remove duplicate tries directories, preserving first-occurrence order.
///
/// Comparison is case-insensitive on Windows (NTFS) and ignores trailing
/// separators and separator style (`\` vs `/`), so `TRY_PATH` repeating a
/// config path cannot spawn duplicate tabs.
pub fn dedupe_paths(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut seen: Vec<String> = Vec::new();
    paths
        .into_iter()
        .filter(|p| {
            let normalized = p.to_string_lossy().replace(char::from(92u8), "/");
            let mut key = normalized.trim_end_matches('/').to_string();
            if cfg!(windows) {
                key = key.to_lowercase();
            }
            if seen.contains(&key) {
                false
            } else {
                seen.push(key);
                true
            }
        })
        .collect()
}

/// Load and merge all configuration sources into a single `AppConfig`.
///
/// Precedence (highest first): CLI flags, environment variables (`TRY_PATH`,
/// `VISUAL`, `EDITOR`), config file values, built-in defaults.
pub fn load_configuration() -> AppConfig {
    let default_path = dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("work")
        .join("tries");

    let mut theme = Theme::default();
    // TRY_PATH is comma-separated like the config file keys, with the same
    // trim/expand treatment; an empty value counts as unset (never the CWD).
    let try_path_list: Vec<PathBuf> = std::env::var_os("TRY_PATH")
        .map(|v| {
            v.to_string_lossy()
                .split(',')
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .map(expand_path)
                .collect()
        })
        .unwrap_or_default();
    let try_path_specified = !try_path_list.is_empty();
    let mut final_paths: Vec<PathBuf> = if try_path_specified {
        try_path_list
    } else {
        vec![default_path.clone()]
    };
    let mut editor_cmd = std::env::var("VISUAL")
        .ok()
        .or_else(|| std::env::var("EDITOR").ok());
    let mut apply_date_prefix = None;
    let mut date_prefix_format = None;
    let mut name_separator = None;
    let mut transparent_background = None;
    let mut show_disk = None;
    let mut show_preview = None;
    let mut show_legend = None;
    let mut show_right_panel = None;
    let mut right_panel_width = None;

    let loaded_config_path = find_config_path();

    if let Some(config) = load_file_config_toml_if_exists() {
        let cfg_paths: Vec<String> = match config.tries_paths {
            Some(v) if !v.is_empty() => v,
            _ => config
                .tries_path
                .map(|s| {
                    s.split(',')
                        .map(|x| x.trim().to_string())
                        .filter(|x| !x.is_empty())
                        .collect()
                })
                .unwrap_or_default(),
        };

        if !cfg_paths.is_empty() && !try_path_specified {
            final_paths = cfg_paths.iter().map(|s| expand_path(s.trim())).collect();
        }
        // Environment wins over the file (documented precedence above).
        if editor_cmd.is_none()
            && let Some(editor) = config.editor
        {
            editor_cmd = Some(editor);
        }
        if let Some(theme_name) = config.theme
            && let Some(found_theme) = Theme::all().into_iter().find(|t| t.name == theme_name)
        {
            theme = found_theme;
        }
        apply_date_prefix = config.apply_date_prefix;
        date_prefix_format = config.date_prefix_format;
        // The separator must be one character the date-prefix parser
        // recognises; anything else (empty, multi-char, whitespace, path
        // separators) would break date round-trips or nest folders and falls
        // back to "-".
        name_separator = config.name_separator.map(|s| normalize_name_separator(&s));
        transparent_background = config.transparent_background;
        show_disk = config.show_disk;
        show_preview = config.show_preview;
        show_legend = config.show_legend;
        show_right_panel = config.show_right_panel;
        right_panel_width = config.right_panel_width;
    }

    if final_paths.is_empty() {
        final_paths.push(default_path);
    }

    // Duplicate tries dirs (e.g. TRY_PATH repeating a config path) would
    // spawn duplicate tabs; dedupe preserving order.
    final_paths = dedupe_paths(final_paths);

    AppConfig {
        tries_dirs: final_paths,
        active_tab: 0,
        theme,
        editor_cmd,
        config_path: loaded_config_path,
        apply_date_prefix,
        date_prefix_format,
        name_separator,
        transparent_background,
        show_disk,
        show_preview,
        show_legend,
        show_right_panel,
        right_panel_width,
    }
}

/// Persist the current configuration to a TOML file at the given path.
///
/// Creates parent directories if they do not exist.
pub fn save_config(path: &Path, config: &Config) -> std::io::Result<()> {
    let mut to_save = config.clone();
    // Keep the legacy singular key in sync for older readers, and persist
    // tries_paths as a TOML array so paths containing commas survive.
    if let Some(paths) = &to_save.tries_paths {
        to_save.tries_path = paths.first().cloned();
    }
    let toml_string = toml::to_string(&to_save).map_err(std::io::Error::other)?;

    if let Some(parent) = path.parent()
        && !parent.exists()
    {
        fs::create_dir_all(parent)?;
    }

    let mut file = fs::File::create(path)?;
    file.write_all(toml_string.as_bytes())?;
    Ok(())
}
