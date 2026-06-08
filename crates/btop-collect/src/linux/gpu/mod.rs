pub mod amd;
pub mod intel;
pub mod nvidia;

use btop_core::types::GpuStats;

pub trait GpuCollector: Send + Sync {
    fn collect(&self) -> Vec<GpuStats>;
    fn vendor_name(&self) -> &str;
}

pub fn create_all() -> Vec<Box<dyn GpuCollector>> {
    let mut collectors: Vec<Box<dyn GpuCollector>> = Vec::new();
    collectors.push(Box::new(nvidia::NvidiaCollector));
    collectors.push(Box::new(amd::AmdCollector));
    collectors.push(Box::new(intel::IntelCollector));
    collectors
}

pub fn collect_all() -> Vec<GpuStats> {
    let mut results = Vec::new();
    for collector in create_all() {
        results.extend(collector.collect());
    }
    results
}

pub fn has_gpu() -> bool {
    !collect_all().is_empty()
}
