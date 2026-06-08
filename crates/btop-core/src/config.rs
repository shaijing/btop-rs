use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::error::BtopError;

fn default_color_theme() -> String {
    "default".to_string()
}

fn default_graph_symbol() -> String {
    "braille".to_string()
}

fn default_graph_symbol_cpu() -> String {
    "default".to_string()
}

fn default_graph_symbol_mem() -> String {
    "default".to_string()
}

fn default_graph_symbol_net() -> String {
    "default".to_string()
}

fn default_graph_symbol_proc() -> String {
    "default".to_string()
}

fn default_shown_boxes() -> String {
    "cpu,mem,net,proc".to_string()
}

fn default_update_ms() -> u64 {
    2000
}

fn default_proc_sorting() -> String {
    "cpu".to_string()
}

fn default_draw_clock() -> String {
    "%X".to_string()
}

fn default_cpu_graph_upper() -> String {
    "total".to_string()
}

fn default_cpu_graph_lower() -> String {
    "total".to_string()
}

fn default_log_level() -> String {
    "WARNING".to_string()
}

fn default_temp_scale() -> String {
    "celsius".to_string()
}

fn default_net_color_low() -> u32 {
    0x50fa7b
}

fn default_net_color_mid() -> u32 {
    0xf1fa8c
}

fn default_net_color_high() -> u32 {
    0xff5555
}

fn default_true() -> bool {
    true
}

fn default_false() -> bool {
    false
}

/// Global btop configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default = "default_color_theme")]
    pub color_theme: String,

    #[serde(default = "default_true")]
    pub theme_background: bool,

    #[serde(default = "default_true")]
    pub truecolor: bool,

    #[serde(default = "default_false")]
    pub force_tty: bool,

    #[serde(default = "default_false")]
    pub vim_keys: bool,

    #[serde(default = "default_true")]
    pub rounded_corners: bool,

    #[serde(default = "default_graph_symbol")]
    pub graph_symbol: String,

    #[serde(default = "default_graph_symbol_cpu")]
    pub graph_symbol_cpu: String,

    #[serde(default = "default_graph_symbol_mem")]
    pub graph_symbol_mem: String,

    #[serde(default = "default_graph_symbol_net")]
    pub graph_symbol_net: String,

    #[serde(default = "default_graph_symbol_proc")]
    pub graph_symbol_proc: String,

    #[serde(default = "default_shown_boxes")]
    pub shown_boxes: String,

    #[serde(default = "default_update_ms")]
    pub update_ms: u64,

    #[serde(default = "default_proc_sorting")]
    pub proc_sorting: String,

    #[serde(default = "default_false")]
    pub proc_reversed: bool,

    #[serde(default = "default_false")]
    pub proc_tree: bool,

    #[serde(default = "default_true")]
    pub proc_colors: bool,

    #[serde(default = "default_true")]
    pub proc_gradient: bool,

    #[serde(default = "default_false")]
    pub proc_per_core: bool,

    #[serde(default = "default_true")]
    pub proc_mem_bytes: bool,

    #[serde(default = "default_true")]
    pub check_temp: bool,

    #[serde(default = "default_draw_clock")]
    pub draw_clock: String,

    #[serde(default = "default_true")]
    pub background_update: bool,

    #[serde(default)]
    pub custom_cpu_name: String,

    #[serde(default = "default_cpu_graph_upper")]
    pub cpu_graph_upper: String,

    #[serde(default = "default_cpu_graph_lower")]
    pub cpu_graph_lower: String,

    #[serde(default = "default_true")]
    pub cpu_invert_lower: bool,

    #[serde(default = "default_false")]
    pub cpu_single_graph: bool,

    #[serde(default = "default_true")]
    pub show_cpu_freq: bool,

    #[serde(default = "default_true")]
    pub show_core_temp: bool,

    #[serde(default = "default_false")]
    pub show_core_freq: bool,

    #[serde(default = "default_false")]
    pub disk_free: bool,

    #[serde(default = "default_false")]
    pub disk_io_mode: bool,

    #[serde(default = "default_false")]
    pub net_sync: bool,

    #[serde(default = "default_true")]
    pub net_auto: bool,

    #[serde(default = "default_false")]
    pub net_color_fixed: bool,

    #[serde(default = "default_net_color_low")]
    pub net_color_low: u32,

    #[serde(default = "default_net_color_mid")]
    pub net_color_mid: u32,

    #[serde(default = "default_net_color_high")]
    pub net_color_high: u32,

    #[serde(default = "default_log_level")]
    pub log_level: String,

    #[serde(default = "default_temp_scale")]
    pub temp_scale: String,

    #[serde(default = "default_false")]
    pub base_10_sizes: bool,

    #[serde(default = "default_true")]
    pub show_battery: bool,

    #[serde(default)]
    pub selected_battery: String,

    #[serde(default = "default_true")]
    pub show_uptime: bool,

    #[serde(default = "default_false")]
    pub show_gpu: bool,

    #[serde(default = "default_false")]
    pub show_disks: bool,

    #[serde(default = "default_false")]
    pub show_net: bool,

    #[serde(default = "default_true")]
    pub show_cpu: bool,

    #[serde(default = "default_true")]
    pub show_mem: bool,

    #[serde(default = "default_true")]
    pub show_proc: bool,

    #[serde(default = "default_false")]
    pub detailed_cpu: bool,

    #[serde(default = "default_false")]
    pub detailed_mem: bool,

    #[serde(default = "default_false")]
    pub detailed_net: bool,

    #[serde(default = "default_false")]
    pub detailed_proc: bool,

    #[serde(default = "default_false")]
    pub detailed_disk: bool,

    #[serde(default = "default_false")]
    pub detailed_battery: bool,

    #[serde(default = "default_false")]
    pub detailed_gpu: bool,

    #[serde(default = "default_false")]
    pub enable_cache: bool,

    #[serde(default = "default_false")]
    pub use_psutil: bool,

    #[serde(default = "default_false")]
    pub debug: bool,

    #[serde(default)]
    pub presets: Vec<String>,

    #[serde(skip)]
    pub config_path: Option<PathBuf>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            color_theme: default_color_theme(),
            theme_background: true,
            truecolor: true,
            force_tty: false,
            vim_keys: false,
            rounded_corners: true,
            graph_symbol: default_graph_symbol(),
            graph_symbol_cpu: default_graph_symbol_cpu(),
            graph_symbol_mem: default_graph_symbol_mem(),
            graph_symbol_net: default_graph_symbol_net(),
            graph_symbol_proc: default_graph_symbol_proc(),
            shown_boxes: default_shown_boxes(),
            update_ms: default_update_ms(),
            proc_sorting: default_proc_sorting(),
            proc_reversed: false,
            proc_tree: false,
            proc_colors: true,
            proc_gradient: true,
            proc_per_core: false,
            proc_mem_bytes: true,
            check_temp: true,
            draw_clock: default_draw_clock(),
            background_update: true,
            custom_cpu_name: String::new(),
            cpu_graph_upper: default_cpu_graph_upper(),
            cpu_graph_lower: default_cpu_graph_lower(),
            cpu_invert_lower: true,
            cpu_single_graph: false,
            show_cpu_freq: true,
            show_core_temp: true,
            show_core_freq: false,
            disk_free: false,
            disk_io_mode: false,
            net_sync: false,
            net_auto: true,
            net_color_fixed: false,
            net_color_low: default_net_color_low(),
            net_color_mid: default_net_color_mid(),
            net_color_high: default_net_color_high(),
            log_level: default_log_level(),
            temp_scale: default_temp_scale(),
            base_10_sizes: false,
            show_battery: true,
            selected_battery: String::new(),
            show_uptime: true,
            show_gpu: false,
            show_disks: false,
            show_net: false,
            show_cpu: true,
            show_mem: true,
            show_proc: true,
            detailed_cpu: false,
            detailed_mem: false,
            detailed_net: false,
            detailed_proc: false,
            detailed_disk: false,
            detailed_battery: false,
            detailed_gpu: false,
            enable_cache: false,
            use_psutil: false,
            debug: false,
            presets: Vec::new(),
            config_path: None,
        }
    }
}

impl Config {
    /// Load configuration from an explicit path or default locations.
    pub fn load(path: Option<std::path::PathBuf>) -> Result<Self, BtopError> {
        match path {
            Some(p) => Self::load_from(p),
            None => Self::load_default(),
        }
    }

    /// Load configuration from the standard XDG config directory.
    ///
    /// Searches for `btop/btop.conf` (or `btop/config.toml` as fallback).
    /// If no file is found, returns a default `Config`.
    pub fn load_default() -> Result<Self, BtopError> {
        let config_dir = dirs::config_dir().ok_or_else(|| {
            BtopError::Other("Could not determine config directory".to_string())
        })?;

        let paths = [
            config_dir.join("btop").join("config.toml"),
            config_dir.join("btop").join("btop.conf"),
        ];

        for path in &paths {
            if path.exists() {
                let content = std::fs::read_to_string(path).map_err(|e| BtopError::FileRead {
                    file: path.display().to_string(),
                    source: e,
                })?;
                let mut config: Config = toml::from_str(&content).map_err(BtopError::ConfigParse)?;
                config.config_path = Some(path.clone());
                return Ok(config);
            }
        }

        let config = Config {
            config_path: Some(paths[0].clone()),
            ..Config::default()
        };
        Ok(config)
    }

    /// Load configuration from an explicit path.
    pub fn load_from<P: AsRef<Path>>(path: P) -> Result<Self, BtopError> {
        let path = path.as_ref();
        if !path.exists() {
            return Err(BtopError::ConfigNotFound {
                path: path.display().to_string(),
            });
        }
        let content = std::fs::read_to_string(path).map_err(|e| BtopError::FileRead {
            file: path.display().to_string(),
            source: e,
        })?;
        let mut config: Config = toml::from_str(&content).map_err(BtopError::ConfigParse)?;
        config.config_path = Some(path.to_path_buf());
        Ok(config)
    }

    /// Save the configuration back to its file path.
    pub fn save(&self) -> Result<(), BtopError> {
        let path = self
            .config_path
            .as_ref()
            .ok_or_else(|| BtopError::Other("No config path set".to_string()))?;

        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| BtopError::FileRead {
                file: parent.display().to_string(),
                source: e,
            })?;
        }

        let content = toml::to_string_pretty(self).map_err(BtopError::ConfigSerialize)?;
        std::fs::write(path, content).map_err(|e| BtopError::FileRead {
            file: path.display().to_string(),
            source: e,
        })?;
        Ok(())
    }

    /// Save the configuration to an explicit path.
    pub fn save_to<P: AsRef<Path>>(&self, path: P) -> Result<(), BtopError> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| BtopError::FileRead {
                file: parent.display().to_string(),
                source: e,
            })?;
        }
        let content = toml::to_string_pretty(self).map_err(BtopError::ConfigSerialize)?;
        std::fs::write(path, content).map_err(|e| BtopError::FileRead {
            file: path.display().to_string(),
            source: e,
        })?;
        Ok(())
    }
}
