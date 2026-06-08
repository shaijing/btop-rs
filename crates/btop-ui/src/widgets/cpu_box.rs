use ratatui::{
    layout::Rect,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use btop_core::types::CpuStats;
use crate::theme::ThemeManager;
use crate::widgets::graph::{Graph, GraphSymbol};

/// Render the CPU usage box.
pub fn render(frame: &mut Frame, area: Rect, cpu: &CpuStats, theme: &ThemeManager, graph_symbol: &str) {
    if area.width < 10 || area.height < 3 {
        return;
    }

    let symbol = graph_symbol.parse().unwrap_or(GraphSymbol::Braille);
    let border_style = theme.style("border");
    let title_style = theme.style("title");
    let main_style = theme.style("main");

    let title = format!(" CPU [{}%] ", cpu.total_percent.round());
    let block = Block::default()
        .borders(Borders::ALL)
        .title(Span::styled(title, title_style))
        .border_style(border_style)
        .style(main_style);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    // Render per-core usage bars
    let core_count = cpu.cores.len();
    if core_count == 0 || inner.height == 0 {
        return;
    }

    let bar_height = 1;
    let graph_height = inner.height.saturating_sub(core_count as u16 * bar_height);
    let mut y = inner.y;

    // Core usage bars
    let core_colors = [
        "graph_cpu_core1",
        "graph_cpu_core2",
        "graph_cpu_core3",
        "graph_cpu_core4",
    ];

    for (i, core) in cpu.cores.iter().enumerate() {
        if y >= inner.y + inner.height {
            break;
        }
        let usage = core.user + core.system;
        let color_key = core_colors[i % core_colors.len()];
        let color = theme.graph_color(color_key);
        let filled = (usage / 100.0 * inner.width as f64).round() as usize;
        let filled = filled.min(inner.width as usize);

        let bar: String = "█".repeat(filled);
        let empty: String = " ".repeat(inner.width as usize - filled);
        let line = Line::from(vec![
            Span::styled(format!("{:>3} ", i), main_style),
            Span::styled(bar, ratatui::style::Style::default().fg(color)),
            Span::styled(empty, main_style),
        ]);

        let rect = Rect { y, ..inner };
        frame.render_widget(Paragraph::new(line), rect);
        y += bar_height;
    }

    // CPU graph
    if graph_height > 0 {
        let graph_area = Rect {
            y,
            height: inner.y + inner.height - y,
            ..inner
        };
        let mut graph = Graph::new(graph_area.width as usize, graph_area.height as usize, symbol);
        graph.push(cpu.total_percent / 100.0);
        graph.render(frame, graph_area, theme.graph_color("graph_cpu"));
    }
}
