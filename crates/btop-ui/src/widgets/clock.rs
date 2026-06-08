use ratatui::{
    layout::Rect,
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

use crate::theme::ThemeManager;

/// Render a clock widget showing the current time.
pub fn render(frame: &mut Frame, area: Rect, clock_format: &str, theme: &ThemeManager) {
    if area.width < 6 {
        return;
    }

    let now = chrono::Local::now();
    let time_str = now.format(clock_format).to_string();

    let style = theme.style("hi_fg");
    let line = Line::from(Span::styled(time_str, style));
    let paragraph = Paragraph::new(line);
    frame.render_widget(paragraph, area);
}
