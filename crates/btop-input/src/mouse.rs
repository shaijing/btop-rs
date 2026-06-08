use ratatui::layout::Rect;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum UiRegion {
    #[default]
    None,
    Cpu,
    Memory,
    Network,
    Disk,
    Process,
    Gpu(usize),
    Battery,
}

pub fn detect_region(_column: u16, _row: u16, _layout: &[Rect]) -> UiRegion {
    UiRegion::None
}