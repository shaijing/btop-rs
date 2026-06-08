use std::collections::HashMap;
use btop_core::{Config, Theme, DEFAULT_THEME, TTY_THEME};
use ratatui::style::{Color, Modifier, Style};

/// Manages theme colors and provides semantic style lookups.
pub struct ThemeManager {
    theme: Theme,
    styles: HashMap<String, Style>,
    truecolor: bool,
    tty_mode: bool,
    low_color: bool,
}

impl ThemeManager {
    /// Load a theme by name, applying TTY and low-color mode settings.
    pub fn load(theme_name: &str, tty_mode: bool, low_color: bool, config: &Config) -> Self {
        let truecolor = config.truecolor && !tty_mode && !low_color;

        let theme = if tty_mode {
            toml::from_str(TTY_THEME).unwrap_or_default()
        } else {
            Self::find_theme(theme_name).unwrap_or_else(|| {
                toml::from_str(DEFAULT_THEME).unwrap_or_default()
            })
        };

        let mut mgr = Self {
            theme,
            styles: HashMap::new(),
            truecolor,
            tty_mode,
            low_color,
        };
        mgr.build_styles();
        mgr
    }

    /// Search XDG data directories for a theme file.
    fn find_theme(name: &str) -> Option<Theme> {
        if name.eq_ignore_ascii_case("default") || name.is_empty() {
            return toml::from_str(DEFAULT_THEME).ok();
        }
        if name.eq_ignore_ascii_case("tty") {
            return toml::from_str(TTY_THEME).ok();
        }

        let search_dirs = Self::theme_search_dirs();
        for dir in search_dirs {
            let path = dir.join("btop").join("themes").join(format!("{}.theme", name));
            if path.exists()
                && let Ok(content) = std::fs::read_to_string(&path)
                && let Ok(theme) = toml::from_str(&content)
            {
                return Some(theme);
            }
        }
        None
    }

    /// Return XDG data directories for theme search.
    fn theme_search_dirs() -> Vec<std::path::PathBuf> {
        let mut dirs = Vec::new();
        if let Some(d) = dirs::data_dir() {
            dirs.push(d);
        }
        if let Some(d) = dirs::data_local_dir() {
            dirs.push(d);
        }
        if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
            dirs.push(std::path::PathBuf::from(xdg));
        }
        if let Ok(xdg_dirs) = std::env::var("XDG_DATA_DIRS") {
            for d in xdg_dirs.split(':') {
                dirs.push(std::path::PathBuf::from(d));
            }
        }
        dirs
    }

    /// Parse a color string, supporting truecolor hex and 256-color named colors.
    pub fn parse_color(&self, color_str: &str) -> Color {
        let s = color_str.trim();

        // "default" means terminal default
        if s.eq_ignore_ascii_case("default") || s == "-" {
            return Color::Reset;
        }

        // Hex truecolor: #RRGGBB
        if s.starts_with('#') && s.len() == 7 {
            if self.truecolor
                && let Ok(r) = u8::from_str_radix(&s[1..3], 16)
                && let Ok(g) = u8::from_str_radix(&s[3..5], 16)
                && let Ok(b) = u8::from_str_radix(&s[5..7], 16)
            {
                return Color::Rgb(r, g, b);
            }
            // Fallback: approximate to 256-color
            return Self::hex_to_256(s);
        }

        // Named ANSI colors
        Self::named_color(s)
    }

    /// Convert a hex color string to the nearest 256-color index.
    fn hex_to_256(hex: &str) -> Color {
        let r = u8::from_str_radix(&hex[1..3], 16).unwrap_or(0);
        let g = u8::from_str_radix(&hex[3..5], 16).unwrap_or(0);
        let b = u8::from_str_radix(&hex[5..7], 16).unwrap_or(0);

        // 6x6x6 color cube: indices 16-231
        let ri = Self::quantize(r);
        let gi = Self::quantize(g);
        let bi = Self::quantize(b);
        let idx = 16 + 36 * ri + 6 * gi + bi;
        Color::Indexed(idx)
    }

    /// Quantize a byte value to 0-5 for 256-color cube.
    fn quantize(v: u8) -> u8 {
        if v < 48 { 0 }
        else if v < 115 { 1 }
        else { (v as u16 - 35) as u8 / 40 }
    }

    /// Map a named color string to a ratatui Color.
    fn named_color(name: &str) -> Color {
        match name.to_lowercase().as_str() {
            "black" => Color::Black,
            "red" => Color::Red,
            "green" => Color::Green,
            "yellow" => Color::Yellow,
            "blue" => Color::Blue,
            "magenta" => Color::Magenta,
            "cyan" => Color::Cyan,
            "white" => Color::White,
            "bright_black" | "gray" => Color::DarkGray,
            "bright_red" => Color::LightRed,
            "bright_green" => Color::LightGreen,
            "bright_yellow" => Color::LightYellow,
            "bright_blue" => Color::LightBlue,
            "bright_magenta" => Color::LightMagenta,
            "bright_cyan" => Color::LightCyan,
            "bright_white" => Color::Gray,
            _ => Color::Reset,
        }
    }

    /// Build the semantic style map from the theme's color definitions.
    fn build_styles(&mut self) {
        let mut styles = HashMap::new();

        let fg = self.resolve_color("main_fg");
        let bg = self.resolve_color("main_bg");
        styles.insert("main".to_string(), Style::default().fg(fg).bg(bg));

        let title_fg = self.resolve_color("title");
        styles.insert("title".to_string(), Style::default().fg(title_fg).bg(bg));

        let hi_fg = self.resolve_color("hi_fg");
        styles.insert("hi_fg".to_string(), Style::default().fg(hi_fg));

        let sel_bg = self.resolve_color("selected_bg");
        let sel_fg = self.resolve_color("selected_fg");
        styles.insert("selected".to_string(), Style::default().fg(sel_fg).bg(sel_bg));

        let inactive_fg = self.resolve_color("inactive_fg");
        styles.insert("inactive".to_string(), Style::default().fg(inactive_fg));

        // Graph colors
        for key in &[
            "graph_cpu", "graph_cpu_core1", "graph_cpu_core2",
            "graph_cpu_core3", "graph_cpu_core4",
            "graph_mem", "graph_swap",
            "graph_net", "graph_net_upload",
            "proc_misc",
        ] {
            let color = self.resolve_color(key);
            styles.insert(key.to_string(), Style::default().fg(color));
        }

        // Border style
        styles.insert("border".to_string(), Style::default().fg(inactive_fg));

        // Header style
        styles.insert(
            "header".to_string(),
            Style::default().fg(title_fg).bg(bg).add_modifier(Modifier::BOLD),
        );

        self.styles = styles;
    }

    /// Resolve a semantic color name from the theme.
    fn resolve_color(&self, name: &str) -> Color {
        self.theme
            .colors
            .get(name)
            .map(|s| self.parse_color(s))
            .unwrap_or(Color::Reset)
    }

    /// Look up a semantic style by name.
    pub fn style(&self, name: &str) -> Style {
        self.styles.get(name).copied().unwrap_or_default()
    }

    /// Get the background color from the theme.
    pub fn bg_color(&self) -> Color {
        self.resolve_color("main_bg")
    }

    /// Get a graph color by semantic name.
    pub fn graph_color(&self, name: &str) -> Color {
        self.resolve_color(name)
    }

    /// Whether we are in TTY mode.
    pub fn is_tty(&self) -> bool {
        self.tty_mode
    }

    /// Whether we are in low-color mode.
    pub fn is_low_color(&self) -> bool {
        self.low_color
    }
}
