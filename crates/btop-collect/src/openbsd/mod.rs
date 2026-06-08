use btop_core::collector::SystemCollector;
use btop_core::error::CollectorError;
use btop_core::types::SystemSnapshot;

pub struct OpenBsdCollector;

impl OpenBsdCollector {
    pub fn new() -> Self {
        Self
    }
}

impl Default for OpenBsdCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl SystemCollector for OpenBsdCollector {
    fn collect(&self) -> Result<SystemSnapshot, CollectorError> {
        Ok(SystemSnapshot::default())
    }

    fn name(&self) -> &str {
        "openbsd"
    }
}
