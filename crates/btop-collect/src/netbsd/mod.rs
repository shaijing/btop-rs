use btop_core::collector::SystemCollector;
use btop_core::error::CollectorError;
use btop_core::types::SystemSnapshot;

pub struct NetBsdCollector;

impl NetBsdCollector {
    pub fn new() -> Self {
        Self
    }
}

impl Default for NetBsdCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl SystemCollector for NetBsdCollector {
    fn collect(&self) -> Result<SystemSnapshot, CollectorError> {
        Ok(SystemSnapshot::default())
    }

    fn name(&self) -> &str {
        "netbsd"
    }
}
