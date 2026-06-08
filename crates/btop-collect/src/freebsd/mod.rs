use btop_core::collector::SystemCollector;
use btop_core::error::CollectorError;
use btop_core::types::SystemSnapshot;

pub struct FreeBsdCollector;

impl FreeBsdCollector {
    pub fn new() -> Self {
        Self
    }
}

impl Default for FreeBsdCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl SystemCollector for FreeBsdCollector {
    fn collect(&self) -> Result<SystemSnapshot, CollectorError> {
        Ok(SystemSnapshot::default())
    }

    fn name(&self) -> &str {
        "freebsd"
    }
}
