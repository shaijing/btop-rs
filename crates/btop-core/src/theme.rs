use std::collections::HashMap;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Theme {
    pub name: String,
    pub colors: HashMap<String, String>,
}

pub const DEFAULT_THEME: &str = r##"
name = "Default"

[colors]
main_bg = "#1e1e1e"
main_fg = "#c0c0c0"
title = "#ffffff"
hi_fg = "#ffffff"
selected_bg = "#3a3a3a"
selected_fg = "#ffffff"
inactive_fg = "#808080"
graph_cpu = "#50fa7b"
graph_cpu_core1 = "#8be9fd"
graph_cpu_core2 = "#ff79c6"
graph_cpu_core3 = "#bd93f9"
graph_cpu_core4 = "#ffb86c"
graph_mem = "#8be9fd"
graph_swap = "#ff79c6"
graph_net = "#50fa7b"
graph_net_upload = "#ff5555"
proc_misc = "#bd93f9"
"##;

pub const TTY_THEME: &str = r##"
name = "TTY"

[colors]
main_bg = "default"
main_fg = "white"
title = "white"
hi_fg = "white"
selected_bg = "blue"
selected_fg = "black"
inactive_fg = "bright_black"
graph_cpu = "green"
graph_cpu_core1 = "cyan"
graph_cpu_core2 = "magenta"
graph_cpu_core3 = "blue"
graph_cpu_core4 = "yellow"
graph_mem = "cyan"
graph_swap = "magenta"
graph_net = "green"
graph_net_upload = "red"
proc_misc = "blue"
"##;
