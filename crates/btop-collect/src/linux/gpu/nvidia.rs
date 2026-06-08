use btop_core::types::GpuStats;

use super::GpuCollector;

pub struct NvidiaCollector;

impl GpuCollector for NvidiaCollector {
    fn collect(&self) -> Vec<GpuStats> {
        Vec::new()
    }

    fn vendor_name(&self) -> &str {
        "nvidia"
    }
}
