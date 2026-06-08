use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    Frame,
};

use btop_core::types::SystemSnapshot;
use btop_core::Config;
use crate::theme::ThemeManager;
use crate::menus::MenuState;
use crate::widgets;

/// Layout areas for the main display.
pub struct LayoutAreas {
    pub cpu: Rect,
    pub mem: Rect,
    pub net: Rect,
    pub disk: Rect,
    pub proc: Rect,
    pub clock: Rect,
}

/// Compute layout areas based on config and terminal size.
fn compute_layout(frame_area: Rect, config: &Config) -> LayoutAreas {
    let show_cpu = config.show_cpu;
    let show_mem = config.show_mem;
    let show_net = config.show_net;
    let show_disk = config.show_disks;
    let show_proc = config.show_proc;

    // Count visible boxes for the top section
    let mut top_count = 0u16;
    if show_cpu { top_count += 1; }
    if show_mem { top_count += 1; }
    if show_net { top_count += 1; }
    if show_disk { top_count += 1; }

    let has_top = top_count > 0;
    let has_proc = show_proc;

    // Reserve 1 row for clock at the top if draw_clock is set
    let clock_height: u16 = if config.draw_clock.is_empty() { 0 } else { 1 };

    let (clock_area, rest) = if clock_height > 0 {
        let split = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(clock_height), Constraint::Min(0)])
            .split(frame_area);
        (split[0], split[1])
    } else {
        (Rect::default(), frame_area)
    };

    let (top_area, proc_area) = if has_top && has_proc {
        let top_height = if top_count * 6 < rest.height / 2 {
            top_count * 6
        } else {
            rest.height / 2
        };
        let split = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(top_height.max(top_count)), Constraint::Min(3)])
            .split(rest);
        (split[0], split[1])
    } else if has_top {
        (rest, Rect::default())
    } else if has_proc {
        (Rect::default(), rest)
    } else {
        (Rect::default(), Rect::default())
    };

    // Split top area into rows for each visible box
    let mut constraints = Vec::new();
    if show_cpu { constraints.push(Constraint::Min(3)); }
    if show_mem { constraints.push(Constraint::Min(3)); }
    if show_net { constraints.push(Constraint::Min(3)); }
    if show_disk { constraints.push(Constraint::Min(3)); }

    let top_chunks = if !constraints.is_empty() {
        Layout::default()
            .direction(Direction::Vertical)
            .constraints(constraints)
            .split(top_area)
            .to_vec()
    } else {
        Vec::new()
    };

    let mut idx = 0;
    let cpu = if show_cpu { top_chunks.get(idx).copied().unwrap_or_default() } else { Rect::default() };
    if show_cpu { idx += 1; }
    let mem = if show_mem { top_chunks.get(idx).copied().unwrap_or_default() } else { Rect::default() };
    if show_mem { idx += 1; }
    let net = if show_net { top_chunks.get(idx).copied().unwrap_or_default() } else { Rect::default() };
    if show_net { idx += 1; }
    let disk = if show_disk { top_chunks.get(idx).copied().unwrap_or_default() } else { Rect::default() };

    LayoutAreas {
        cpu,
        mem,
        net,
        disk,
        proc: proc_area,
        clock: clock_area,
    }
}

/// Render the full application frame.
pub fn render(
    frame: &mut Frame,
    snapshot: &SystemSnapshot,
    config: &Config,
    theme: &ThemeManager,
    active_menu: &Option<MenuState>,
    proc_scroll: usize,
) {
    let areas = compute_layout(frame.area(), config);

    // Clear the frame with background color
    let bg = theme.bg_color();
    frame.render_widget(
        ratatui::widgets::Block::default().style(ratatui::style::Style::default().bg(bg)),
        frame.area(),
    );

    // Clock
    if !config.draw_clock.is_empty() && areas.clock.height > 0 {
        widgets::render_clock(frame, areas.clock, &config.draw_clock, theme);
    }

    // CPU box
    if config.show_cpu && areas.cpu.height > 0 {
        let graph_symbol = if config.graph_symbol_cpu == "default" {
            &config.graph_symbol
        } else {
            &config.graph_symbol_cpu
        };
        widgets::render_cpu_box(frame, areas.cpu, &snapshot.cpu, theme, graph_symbol);
    }

    // Memory box
    if config.show_mem && areas.mem.height > 0 {
        widgets::render_mem_box(frame, areas.mem, &snapshot.memory, theme, config.base_10_sizes);
    }

    // Network box
    if config.show_net && areas.net.height > 0 {
        widgets::render_net_box(frame, areas.net, &snapshot.network, theme, config.base_10_sizes);
    }

    // Disk box
    if config.show_disks && areas.disk.height > 0 {
        widgets::render_disk_box(frame, areas.disk, &snapshot.disks, theme, config.base_10_sizes);
    }

    // Process list
    if config.show_proc && areas.proc.height > 0 {
        widgets::render_proc_box(frame, areas.proc, &snapshot.processes, theme, proc_scroll, config.base_10_sizes);
    }

    // Active menu overlay
    if let Some(menu) = active_menu {
        menu.render(frame, frame.area(), theme);
    }
}
