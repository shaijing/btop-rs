use ratatui::{
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

/// A simple gauge/progress bar helper.
pub struct Gauge {
    /// Current value (0.0 - 1.0).
    pub ratio: f64,
    /// Label displayed on the gauge.
    pub label: String,
    /// Foreground color for the filled portion.
    pub fg_color: Color,
    /// Background color for the unfilled portion.
    pub bg_color: Color,
}

impl Gauge {
    pub fn new(ratio: f64, label: impl Into<String>, fg_color: Color, bg_color: Color) -> Self {
        Self {
            ratio: ratio.clamp(0.0, 1.0),
            label: label.into(),
            fg_color,
            bg_color,
        }
    }

    /// Render the gauge into the given area.
    pub fn render(&self, frame: &mut Frame, area: Rect) {
        if area.width < 2 {
            return;
        }

        let width = area.width as usize;
        let filled = (self.ratio * width as f64).round() as usize;
        let filled = filled.min(width);

        let filled_str: String = "█".repeat(filled);
        let empty_str: String = " ".repeat(width - filled);

        let line = Line::from(vec![
            Span::styled(filled_str, Style::default().fg(self.fg_color)),
            Span::styled(empty_str, Style::default().fg(self.bg_color)),
        ]);

        let paragraph = Paragraph::new(line);
        frame.render_widget(paragraph, area);
    }
}
