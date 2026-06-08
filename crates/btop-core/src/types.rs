// Data types are used directly by other modules; serde imports reserved for future use.
// use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default)]
pub struct SystemSnapshot {
    pub cpu: CpuStats,
    pub memory: MemStats,
    pub disks: Vec<DiskStats>,
    pub network: Vec<NetStats>,
    pub processes: Vec<Process>,
    pub gpus: Vec<GpuStats>,
    pub battery: Vec<BatteryStats>,
    pub temperatures: Vec<SensorTemp>,
    pub uptime: u64,
    pub timestamp: f64,
}

#[derive(Debug, Clone, Default)]
pub struct CpuStats {
    pub name: String,
    pub cores: Vec<CpuCoreStats>,
    pub total_percent: f64,
    pub temp: f64,
    pub core_temps: Vec<f64>,
    pub freq: u64,
    pub freq_range: (u64, u64),
    pub watts: f64,
    pub upper_graph_field: CpuField,
    pub lower_graph_field: CpuField,
}

#[derive(Debug, Clone, Default)]
pub struct CpuCoreStats {
    pub id: usize,
    pub user: f64,
    pub system: f64,
    pub idle: f64,
    pub iowait: f64,
    pub nice: f64,
    pub irq: f64,
    pub softirq: f64,
    pub steal: f64,
    pub temp: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CpuField {
    #[default]
    Total,
    User,
    System,
    Idle,
    IOWait,
}

#[derive(Debug, Clone, Default)]
pub struct MemStats {
    pub total: u64,
    pub used: u64,
    pub free: u64,
    pub cached: u64,
    pub available: u64,
    pub swap_total: u64,
    pub swap_used: u64,
    pub swap_free: u64,
    pub zfs_arc: Option<u64>,
}

#[derive(Debug, Clone, Default)]
pub struct DiskStats {
    pub name: String,
    pub mountpoint: String,
    pub fstype: String,
    pub total: u64,
    pub used: u64,
    pub free: u64,
    pub used_percent: f64,
    pub io_read: u64,
    pub io_write: u64,
    pub io_activity: f64,
    pub is_physical: bool,
}

#[derive(Debug, Clone, Default)]
pub struct NetStats {
    pub name: String,
    pub download: u64,
    pub upload: u64,
    pub total_download: u64,
    pub total_upload: u64,
    pub ip: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct Process {
    pub pid: u32,
    pub ppid: u32,
    pub name: String,
    pub cmdline: String,
    pub user: String,
    pub cpu_percent: f64,
    pub mem_bytes: u64,
    pub mem_percent: f64,
    pub threads: u32,
    pub state: ProcessState,
    pub children: Vec<Process>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum ProcessState {
    #[default]
    Running,
    Sleeping,
    Idle,
    Zombie,
    Stopped,
    Unknown,
}

#[derive(Debug, Clone, Default)]
pub struct GpuStats {
    pub index: usize,
    pub name: String,
    pub vendor: GpuVendor,
    pub utilization: f64,
    pub memory_used: u64,
    pub memory_total: u64,
    pub temperature: f64,
    pub power: f64,
    pub core_clock: u64,
    pub memory_clock: u64,
    pub fan_speed: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum GpuVendor {
    Nvidia,
    Amd,
    Intel,
    #[default]
    Unknown,
}

#[derive(Debug, Clone, Default)]
pub struct BatteryStats {
    pub name: String,
    pub status: BatteryStatus,
    pub percent: f64,
    pub time_remaining: Option<u64>,
    pub watts: f64,
    pub capacity: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum BatteryStatus {
    #[default]
    Unknown,
    Charging,
    Discharging,
    Full,
    NotPresent,
}

#[derive(Debug, Clone, Default)]
pub struct SensorTemp {
    pub name: String,
    pub path: String,
    pub temperature: f32,
}
