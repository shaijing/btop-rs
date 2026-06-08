use ratatui::{
    layout::Rect,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use btop_core::types::DiskStats;
use btop_core::floating_humanizer;
use crate::theme::ThemeManager;

/// Render the disk usage box.
pub fn render(frame: &mut Frame, area: Rect, disks: &[DiskStats], theme: &ThemeManager, base_10: bool) {
    if area.width < 10 || area.height < 3 {
        return;
    }

    let border_style = theme.style("border");
    let title_style = theme.style("title");
    let main_style = theme.style("main");

    let title = " Disks ";
    let block = Block::default()
        .borders(Borders::ALL)
        .title(Span::styled(title, title_style))
        .border_style(border_style)
        .style(main_style);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.height == 0 || disks.is_empty() {
        return;
    }

    let mut lines = Vec::new();
    for disk in disks.iter().take(inner.height as usize) {
        let used_str = floating_humanizer(disk.used as f64, base_10);
        let total_str = floating_humanizer(disk.total as f64, base_10);
        let pct = disk.used_percent;

        let bar_width = (inner.width as usize).saturating_sub(30);
        let filled = if bar_width > 0 {
            (pct / 100.0 * bar_width as f64).round() as usize
        } else {
            0
        };
        let filled = filled.min(bar_width);

        let bar: String = "█".repeat(filled);
        let empty: String = " ".repeat(bar_width.saturating_sub(filled));

        let color = if pct > 90.0 {
            ratatui::style::Color::Red
        } else if pct > 70.0 {
            ratatui::style::Color::Yellow
        } else {
            theme.graph_color("graph_mem")
        };

        lines.push(Line::from(vec![
            Span::styled(format!(" {:<8} ", disk.mountpoint), main_style),
            Span::styled(bar, ratatui::style::Style::default().fg(color)),
            Span::styled(empty, main_style),
            Span::styled(format!(" {}/{} {:.0}%", used_str, total_str, pct), main_style),
        ]));
    }

    let paragraph = Paragraph::new(lines);
    frame.render_widget(paragraph, inner);
}
