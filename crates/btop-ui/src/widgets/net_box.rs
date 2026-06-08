use ratatui::{
    layout::Rect,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use btop_core::types::NetStats;
use btop_core::floating_humanizer;
use crate::theme::ThemeManager;

/// Render the network usage box.
pub fn render(frame: &mut Frame, area: Rect, networks: &[NetStats], theme: &ThemeManager, base_10: bool) {
    if area.width < 10 || area.height < 3 {
        return;
    }

    let border_style = theme.style("border");
    let title_style = theme.style("title");
    let main_style = theme.style("main");

    let title = " Network ";
    let block = Block::default()
        .borders(Borders::ALL)
        .title(Span::styled(title, title_style))
        .border_style(border_style)
        .style(main_style);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.height == 0 || networks.is_empty() {
        return;
    }

    let dl_color = theme.graph_color("graph_net");
    let ul_color = theme.graph_color("graph_net_upload");

    let mut lines = Vec::new();
    for net in networks.iter().take(inner.height as usize / 2) {
        let dl = floating_humanizer(net.download as f64, base_10);
        let ul = floating_humanizer(net.upload as f64, base_10);
        let ip = net.ip.as_deref().unwrap_or("-");

        lines.push(Line::from(vec![
            Span::styled(format!(" {} ", net.name), main_style),
            Span::styled(format!("Down: {}/s ", dl), ratatui::style::Style::default().fg(dl_color)),
            Span::styled(format!("Up: {}/s ", ul), ratatui::style::Style::default().fg(ul_color)),
            Span::styled(format!("IP: {}", ip), main_style),
        ]));
    }

    let paragraph = Paragraph::new(lines);
    frame.render_widget(paragraph, inner);
}
