use std::str::FromStr;

use ratatui::{
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

/// Graph symbol rendering mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphSymbol {
    Braille,
    Block,
    Tty,
}

impl FromStr for GraphSymbol {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "block" => Ok(GraphSymbol::Block),
            "tty" => Ok(GraphSymbol::Tty),
            _ => Ok(GraphSymbol::Braille),
        }
    }
}

/// A graph that renders data as Braille/Block/TTY symbols.
pub struct Graph {
    /// Circular buffer of data values (0.0 - 1.0).
    pub data: Vec<f64>,
    /// Symbol rendering mode.
    pub symbol: GraphSymbol,
    /// Maximum number of data points (width).
    pub width: usize,
    /// Graph height in terminal rows.
    pub height: usize,
}

impl Graph {
    pub fn new(width: usize, height: usize, symbol: GraphSymbol) -> Self {
        Self {
            data: Vec::with_capacity(width),
            symbol,
            width,
            height,
        }
    }

    /// Push a new value (clamped to 0.0-1.0) into the graph.
    pub fn push(&mut self, value: f64) {
        let v = value.clamp(0.0, 1.0);
        if self.data.len() >= self.width {
            self.data.remove(0);
        }
        self.data.push(v);
    }

    /// Render the graph into the given area.
    pub fn render(&self, frame: &mut Frame, area: Rect, color: Color) {
        if area.width < 2 || area.height < 1 {
            return;
        }

        let lines = match self.symbol {
            GraphSymbol::Braille => self.render_braille(area),
            GraphSymbol::Block => self.render_block(area),
            GraphSymbol::Tty => self.render_tty(area),
        };

        let style = Style::default().fg(color);
        let spans: Vec<Line> = lines
            .into_iter()
            .map(|line| Line::from(Span::styled(line, style)))
            .collect();

        let paragraph = Paragraph::new(spans);
        frame.render_widget(paragraph, area);
    }

    fn render_braille(&self, area: Rect) -> Vec<String> {
        let row_count = area.height as usize;
        let col_count = area.width as usize;
        let mut lines = vec![String::new(); row_count];

        // Each braille char represents 2 rows x 4 columns of pixels
        // We map our data to braille patterns
        let data_len = self.data.len();
        if data_len == 0 {
            return lines;
        }

        // Simple approach: each column of data maps to one braille character
        let chars_needed = data_len.min(col_count);
        let start = data_len.saturating_sub(chars_needed);

        for col in 0..chars_needed {
            let val = self.data[start + col];
            // Map value to braille dots (2 rows per char)
            let filled_rows = (val * (row_count as f64 * 2.0)).round() as usize;
            let braille_offset = row_count * 2;

            for (row, line) in lines.iter_mut().enumerate().take(row_count) {
                let dot_row = braille_offset - row * 2 - 1;
                let dot_row2 = braille_offset - row * 2 - 2;

                let mut pattern: u16 = 0x2800;
                if dot_row < filled_rows && dot_row < braille_offset {
                    pattern |= 0x01; // dot 1
                }
                if dot_row2 < filled_rows && dot_row2 < braille_offset {
                    pattern |= 0x02; // dot 2
                }

                let ch = char::from_u32(pattern as u32).unwrap_or(' ');
                line.push(ch);
            }
        }

        lines
    }

    fn render_block(&self, area: Rect) -> Vec<String> {
        let row_count = area.height as usize;
        let col_count = area.width as usize;
        let mut lines = vec![String::new(); row_count];

        let data_len = self.data.len();
        if data_len == 0 {
            return lines;
        }

        let chars_needed = data_len.min(col_count);
        let start = data_len.saturating_sub(chars_needed);

        let block_chars = [' ', '▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

        for col in 0..chars_needed {
            let val = self.data[start + col];
            let idx = (val * (block_chars.len() as f64 - 1.0)).round() as usize;
            let ch = block_chars[idx.min(block_chars.len() - 1)];

            for (row, line) in lines.iter_mut().enumerate().take(row_count) {
                let threshold = (row_count - row) as f64 / row_count as f64;
                if val >= threshold {
                    line.push('█');
                } else if row > 0 {
                    let prev_threshold = (row_count - row + 1) as f64 / row_count as f64;
                    if val >= prev_threshold {
                        line.push(ch);
                    } else {
                        line.push(' ');
                    }
                } else {
                    line.push(ch);
                }
            }
        }

        lines
    }

    fn render_tty(&self, area: Rect) -> Vec<String> {
        let row_count = area.height as usize;
        let col_count = area.width as usize;
        let mut lines = vec![String::new(); row_count];

        let data_len = self.data.len();
        if data_len == 0 {
            return lines;
        }

        let chars_needed = data_len.min(col_count);
        let start = data_len.saturating_sub(chars_needed);

        let tty_chars = [' ', '.', ':', '|', '#'];

        for col in 0..chars_needed {
            let val = self.data[start + col];
            let idx = (val * (tty_chars.len() as f64 - 1.0)).round() as usize;
            let ch = tty_chars[idx.min(tty_chars.len() - 1)];

            for (row, line) in lines.iter_mut().enumerate().take(row_count) {
                let threshold = (row_count - row) as f64 / row_count as f64;
                if val >= threshold {
                    line.push('#');
                } else {
                    line.push(ch);
                }
            }
        }

        lines
    }
}
