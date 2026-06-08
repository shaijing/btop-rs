use btop_core::types::GpuStats;

use super::GpuCollector;

pub struct IntelCollector;

impl GpuCollector for IntelCollector {
    fn collect(&self) -> Vec<GpuStats> {
        Vec::new()
    }

    fn vendor_name(&self) -> &str {
        "intel"
    }
}
