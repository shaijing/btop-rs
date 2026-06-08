use ratatui::{
    layout::Rect,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState},
    Frame,
};

use btop_core::types::Process;
use crate::theme::ThemeManager;

/// Render the process list box.
pub fn render(
    frame: &mut Frame,
    area: Rect,
    processes: &[Process],
    theme: &ThemeManager,
    scroll_offset: usize,
    base_10: bool,
) {
    if area.width < 20 || area.height < 3 {
        return;
    }

    let border_style = theme.style("border");
    let title_style = theme.style("title");
    let main_style = theme.style("main");
    let selected_style = theme.style("selected");

    let title = format!(" Processes [{}] ", processes.len());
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

    // Header
    let header = Line::from(vec![
        Span::styled(format!(" {:>6} ", "PID"), theme.style("hi_fg")),
        Span::styled(format!(" {:<12} ", "NAME"), theme.style("hi_fg")),
        Span::styled(format!(" {:>6} ", "CPU%"), theme.style("hi_fg")),
        Span::styled(format!(" {:>8} ", "MEM"), theme.style("hi_fg")),
        Span::styled(format!(" {:>4} ", "THR"), theme.style("hi_fg")),
        Span::styled(format!(" {:<8} ", "USER"), theme.style("hi_fg")),
        Span::styled(format!(" {:<6} ", "STATE"), theme.style("hi_fg")),
    ]);

    let max_rows = inner.height as usize;
    let visible = processes.len().saturating_sub(scroll_offset);
    let row_count = visible.min(max_rows.saturating_sub(1)); // -1 for header

    let mut lines = vec![header];

    for i in 0..row_count {
        let idx = scroll_offset + i;
        let Some(proc) = processes.get(idx) else { break };

        let style = if i == 0 {
            selected_style
        } else {
            main_style
        };

        let mem_str = if base_10 {
            format!("{:.0}M", proc.mem_bytes as f64 / 1_000_000.0)
        } else {
            format!("{:.0}M", proc.mem_bytes as f64 / 1_048_576.0)
        };

        let state_str = match proc.state {
            btop_core::types::ProcessState::Running => "R",
            btop_core::types::ProcessState::Sleeping => "S",
            btop_core::types::ProcessState::Idle => "I",
            btop_core::types::ProcessState::Zombie => "Z",
            btop_core::types::ProcessState::Stopped => "T",
            _ => "?",
        };

        let name = if proc.name.len() > 12 {
            &proc.name[..12]
        } else {
            &proc.name
        };

        let user = if proc.user.len() > 8 {
            &proc.user[..8]
        } else {
            &proc.user
        };

        lines.push(Line::from(vec![
            Span::styled(format!(" {:>6} ", proc.pid), style),
            Span::styled(format!(" {:<12} ", name), style),
            Span::styled(format!(" {:>5.1}% ", proc.cpu_percent), style),
            Span::styled(format!(" {:>8} ", mem_str), style),
            Span::styled(format!(" {:>4} ", proc.threads), style),
            Span::styled(format!(" {:<8} ", user), style),
            Span::styled(format!(" {:<6} ", state_str), style),
        ]));
    }

    let paragraph = Paragraph::new(lines);
    frame.render_widget(paragraph, inner);

    // Scrollbar
    if processes.len() > max_rows {
        let mut scrollbar_state = ScrollbarState::new(processes.len())
            .position(scroll_offset);
        frame.render_stateful_widget(
            Scrollbar::new(ScrollbarOrientation::VerticalRight),
            area,
            &mut scrollbar_state,
        );
    }
}
