use ratatui::{
    layout::Rect,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use btop_core::types::MemStats;
use btop_core::floating_humanizer;
use crate::theme::ThemeManager;

/// Render the memory usage box.
pub fn render(frame: &mut Frame, area: Rect, mem: &MemStats, theme: &ThemeManager, base_10: bool) {
    if area.width < 10 || area.height < 3 {
        return;
    }

    let border_style = theme.style("border");
    let title_style = theme.style("title");
    let main_style = theme.style("main");

    let used_pct = if mem.total > 0 {
        mem.used as f64 / mem.total as f64 * 100.0
    } else {
        0.0
    };

    let title = format!(" Memory [{:.0}%] ", used_pct);
    let block = Block::default()
        .borders(Borders::ALL)
        .title(Span::styled(title, title_style))
        .border_style(border_style)
        .style(main_style);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.height == 0 {
        return;
    }

    let mem_color = theme.graph_color("graph_mem");
    let swap_color = theme.graph_color("graph_swap");

    // Memory bar
    let bar_width = inner.width as usize;
    let filled = if mem.total > 0 {
        (used_pct / 100.0 * bar_width as f64).round() as usize
    } else {
        0
    };
    let filled = filled.min(bar_width);

    let bar: String = "█".repeat(filled);
    let empty: String = " ".repeat(bar_width - filled);

    let used_str = floating_humanizer(mem.used as f64, base_10);
    let total_str = floating_humanizer(mem.total as f64, base_10);

    let mut lines = vec![Line::from(vec![
        Span::styled(bar, ratatui::style::Style::default().fg(mem_color)),
        Span::styled(empty, main_style),
    ])];

    // Memory info line
    if inner.height > 1 {
        let info = format!("Used: {} / Total: {}", used_str, total_str);
        lines.push(Line::from(Span::styled(info, main_style)));
    }

    // Swap info
    if inner.height > 2 && mem.swap_total > 0 {
        let swap_pct = if mem.swap_total > 0 {
            mem.swap_used as f64 / mem.swap_total as f64 * 100.0
        } else {
            0.0
        };
        let swap_used_str = floating_humanizer(mem.swap_used as f64, base_10);
        let swap_total_str = floating_humanizer(mem.swap_total as f64, base_10);
        let swap_info = format!("Swap: {} / {} ({:.0}%)", swap_used_str, swap_total_str, swap_pct);
        lines.push(Line::from(Span::styled(swap_info, ratatui::style::Style::default().fg(swap_color))));
    }

    let paragraph = Paragraph::new(lines);
    frame.render_widget(paragraph, inner);
}
