pub mod battery;
pub mod cpu;
pub mod disks;
pub mod gpu;
pub mod memory;
pub mod network;
pub mod processes;
pub mod sensors;

use std::sync::Mutex;

use btop_core::collector::SystemCollector;
use btop_core::error::CollectorError;
use btop_core::types::SystemSnapshot;

pub struct LinuxCollector {
    cpu_state: Mutex<cpu::CpuState>,
    net_state: Mutex<network::NetState>,
    disk_state: Mutex<disks::DiskState>,
}

impl LinuxCollector {
    pub fn new() -> Self {
        Self {
            cpu_state: Mutex::new(cpu::CpuState::new()),
            net_state: Mutex::new(network::NetState::new()),
            disk_state: Mutex::new(disks::DiskState::new()),
        }
    }
}

impl Default for LinuxCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl SystemCollector for LinuxCollector {
    fn collect(&self) -> Result<SystemSnapshot, CollectorError> {
        let mut snapshot = SystemSnapshot::default();

        snapshot.cpu = cpu::collect(&self.cpu_state)?;
        snapshot.memory = memory::collect()?;
        snapshot.disks = disks::collect(&self.disk_state)?;
        snapshot.network = network::collect(&self.net_state)?;
        snapshot.processes = processes::collect()?;
        snapshot.gpus = gpu::collect_all();
        snapshot.battery = battery::collect_all();
        snapshot.temperatures = sensors::collect_temps();

        Ok(snapshot)
    }

    fn name(&self) -> &str {
        "linux"
    }

    fn has_battery(&self) -> bool {
        battery::has_battery()
    }

    fn has_gpu(&self) -> bool {
        gpu::has_gpu()
    }
}
