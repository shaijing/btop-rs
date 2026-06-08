use btop_core::collector::SystemCollector;
use btop_core::error::CollectorError;
use btop_core::types::SystemSnapshot;

pub struct MacosCollector;

impl MacosCollector {
    pub fn new() -> Self {
        Self
    }
}

impl Default for MacosCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl SystemCollector for MacosCollector {
    fn collect(&self) -> Result<SystemSnapshot, CollectorError> {
        Ok(SystemSnapshot::default())
    }

    fn name(&self) -> &str {
        "macos"
    }
}
