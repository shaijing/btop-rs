use btop_core::types::GpuStats;

use super::GpuCollector;

pub struct AmdCollector;

impl GpuCollector for AmdCollector {
    fn collect(&self) -> Vec<GpuStats> {
        Vec::new()
    }

    fn vendor_name(&self) -> &str {
        "amd"
    }
}
