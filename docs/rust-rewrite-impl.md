# btop Rust 重写实现方案

> 基于原项目 C++23 源码分析的完整重写蓝图，覆盖项目布局、模块划分、接口定义与数据流设计。

---

## 目录

1. [项目布局](#1-项目布局)
2. [Crate 划分与依赖图](#2-crate-划分与依赖图)
3. [核心接口定义](#3-核心接口定义)
4. [数据采集层设计](#4-数据采集层设计)
5. [UI 层设计](#5-ui-层设计)
6. [菜单系统设计](#6-菜单系统设计)
7. [主题系统设计](#7-主题系统设计)
8. [配置系统设计](#8-配置系统设计)
9. [并发与事件循环](#9-并发与事件循环)
10. [平台适配策略](#10-平台适配策略)
11. [Cargo.toml 完整配置](#11-cargotoml-完整配置)
12. [实现优先级与里程碑](#12-实现优先级与里程碑)

---

## 1. 项目布局

```
btop-rs/
├── Cargo.toml                      # workspace root
├── Cargo.lock
├── build.rs                        # 构建脚本（生成版本号、commit hash）
├── config.h.in                     # （废弃，Rust 用 build.rs + env! 宏替代）
├── rust-toolchain.toml             # 固定 Rust 工具链版本
├── README.md
├── LICENSE
├── .github/
│   └── workflows/
│       ├── ci.yml                  # 全平台 CI
│       ├── release.yml             # 发布构建 + 静态编译
│       └── security-audit.yml      # cargo-audit 安全检查
│
├── themes/                         # 主题文件（直接复用原项目）
│   ├── default.theme
│   ├── tty.theme
│   └── ...
│
├── docs/
│   ├── architecture-analysis.md    # 原项目 C++ 技术栈分析
│   ├── rust-rewrite-tech-stack.md  # Rust 技术栈选型
│   └── rust-rewrite-impl.md        # 本文档
│
├── crates/
│   ├── btop-core/                  # 核心 crate：共享数据模型 + 基础类型
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── types.rs            # 所有统计数据类型定义
│   │       ├── error.rs            # 统一错误类型 (thiserror)
│   │       ├── theme.rs            # 主题数据结构
│   │       ├── config.rs           # 配置数据结构 (serde)
│   │       ├── collector.rs        # 采集器 trait 定义
│   │       ├── input.rs            # 输入事件枚举
│   │       ├── signal.rs           # 信号类型枚举
│   │       └── util.rs             # 工具函数（格式化、单位换算）
│   │
│   ├── btop-collect/               # 数据采集 crate
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs              # 条件编译汇聚各平台实现
│   │       ├── common.rs           # 跨平台共享代码
│   │       ├── linux/
│   │       │   ├── mod.rs
│   │       │   ├── cpu.rs          # CPU 统计（/proc/stat）
│   │       │   ├── memory.rs       # 内存统计（/proc/meminfo）
│   │       │   ├── disks.rs        # 磁盘统计（/proc/diskstats）
│   │       │   ├── network.rs      # 网络统计（/proc/net/dev）
│   │       │   ├── processes.rs    # 进程列表（/proc/pid/*）
│   │       │   ├── sensors.rs      # 温度/风扇传感器（/sys/class/hwmon）
│   │       │   ├── battery.rs      # 电池（/sys/class/power_supply）
│   │       │   ├── zfs.rs          # ZFS ARC 统计（/proc/spl/kstat/zfs/arcstats）
│   │       │   └── gpu/
│   │       │       ├── mod.rs      # GPU 采集器枚举 + 工厂函数
│   │       │       ├── nvidia.rs   # NVML wrapper
│   │       │       ├── amd.rs      # ROCm SMI FFI
│   │       │       └── intel.rs    # sysfs 读取
│   │       ├── macos/
│   │       │   ├── mod.rs
│   │       │   ├── cpu.rs
│   │       │   ├── memory.rs
│   │       │   ├── disks.rs
│   │       │   ├── network.rs
│   │       │   ├── processes.rs
│   │       │   ├── sensors.rs     # SMC + IOKit
│   │       │   └── battery.rs
│   │       ├── freebsd/
│   │       │   ├── mod.rs
│   │       │   └── ...
│   │       ├── openbsd/
│   │       │   ├── mod.rs
│   │       │   └── ...
│   │       └── netbsd/
│   │           ├── mod.rs
│   │           └── ...
│   │
│   ├── btop-ui/                    # UI 渲染 crate
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── app.rs              # 应用主循环（ratatui 事件/渲染循环）
│   │       ├── theme.rs            # 主题颜色管理
│   │       ├── widgets/
│   │       │   ├── mod.rs
│   │       │   ├── cpu_box.rs      # CPU 信息框
│   │       │   ├── mem_box.rs      # 内存信息框
│   │       │   ├── net_box.rs      # 网络信息框
│   │       │   ├── disk_box.rs     # 磁盘信息框
│   │       │   ├── proc_box.rs     # 进程列表
│   │       │   ├── gpu_box.rs      # GPU 信息框
│   │       │   ├── battery_box.rs  # 电池信息框
│   │       │   ├── clock.rs        # 时钟显示
│   │       │   ├── graph.rs        # 通用图表组件（Braille/Block/TTY）
│   │       │   └── gauge.rs        # 仪表组件
│   │       ├── menus/
│   │       │   ├── mod.rs
│   │       │   ├── menu.rs         # 菜单框架（通用弹窗/选择器）
│   │       │   ├── main_menu.rs    # 主菜单
│   │       │   ├── options_menu.rs # 选项菜单
│   │       │   ├── help_menu.rs    # 帮助菜单
│   │       │   └── signal_menu.rs  # 发送信号菜单
│   │       └── draw.rs             # 整体布局编排
│   │
│   ├── btop-input/                 # 输入处理 crate
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── keyboard.rs         # 键盘事件 → Action 映射（含 vim 键位）
│   │       ├── mouse.rs            # 鼠标事件处理
│   │       ├── keybinds.rs         # 可配置快捷键绑定
│   │       └── action.rs           # 用户操作枚举
│   │
│   └── btop-app/                   # 顶层应用 crate（二进制入口）
│       ├── Cargo.toml
│       └── src/
│           ├── main.rs             # 入口：初始化日志→加载配置→启动 App
│           └── cli.rs              # clap CLI 参数定义
│
├── tests/                          # 集成测试
│   ├── config_tests.rs
│   ├── theme_tests.rs
│   ├── collector_tests.rs
│   └── integration_tests.rs
│
├── benches/                        # 性能基准测试
│   └── collector_bench.rs
│
└── scripts/                        # 辅助脚本
    ├── install.sh
    ├── uninstall.sh
    └── static-build.sh             # zigbuild 静态编译脚本
```

---

## 2. Crate 划分与依赖图

### 2.1 Crate 职责矩阵

```
┌─────────────────────────────────────────────────────────────┐
│                      btop-app (二进制入口)                      │
│                 main.rs + cli.rs + tokio 运行时               │
├─────────────────────────────────────────────────────────────┤
│    btop-ui (渲染)        btop-input (输入)    btop-collect (采集) │
│    ├── widgets/          ├── keyboard.rs      ├── linux/       │
│    ├── menus/            ├── mouse.rs         ├── macos/       │
│    ├── draw.rs           ├── keybinds.rs      ├── freebsd/     │
│    └── app.rs            └── action.rs        ├── openbsd/     │
│                                               └── netbsd/     │
├─────────────────────────────────────────────────────────────┤
│                     btop-core (共享数据模型)                     │
│          types.rs  error.rs  theme.rs  config.rs               │
│          collector.rs  input.rs  signal.rs  util.rs            │
└─────────────────────────────────────────────────────────────┘
```

### 2.2 Workspace Cargo.toml

```toml
[workspace]
resolver = "2"
members = [
    "crates/btop-core",
    "crates/btop-collect",
    "crates/btop-ui",
    "crates/btop-input",
    "crates/btop-app",
]

[workspace.dependencies]
# 所有 crate 共享的依赖版本集中管理
tokio = { version = "1", features = ["full"] }
ratatui = "0.29"
crossterm = "0.28"
serde = { version = "1", features = ["derive"] }
toml = "0.8"
thiserror = "2"
tracing = "0.1"
tracing-subscriber = "0.3"
# ...

[workspace.package]
version = "2.0.0"
edition = "2024"
license = "Apache-2.0"
repository = "https://github.com/xxx/btop-rs"
```

### 2.3 Crate 依赖关系

```
btop-app
  ├── btop-core    (因直接使用 Config, Error 等)
  ├── btop-ui      (因包含主循环)
  ├── btop-input   (因需要输入处理)
  └── btop-collect (因需要启动采集)
  btop-ui
  └── btop-core    (因使用 SystemStats 渲染)
  btop-input
  └── btop-core    (因使用 Action 枚举)
  btop-collect
  └── btop-core    (因实现 Collector trait)
```

---

## 3. 核心接口定义

### 3.1 统一数据类型 (`btop-core/src/types.rs`)

```rust
use std::collections::BTreeMap;
use serde::{Deserialize, Serialize};

// ── 核心统计结构（对应原项目 Global::*） ──

#[derive(Debug, Clone, Default)]
pub struct SystemSnapshot {
    pub cpu: CpuStats,
    pub memory: MemStats,
    pub disks: Vec<DiskStats>,
    pub network: Vec<NetStats>,
    pub processes: Vec<Process>,
    pub gpus: Vec<GpuStats>,
    pub battery: Vec<BatteryStats>,
    pub uptime: u64,          // seconds
    pub timestamp: f64,       // Unix 时间戳
}

// ── CPU ──

#[derive(Debug, Clone, Default)]
pub struct CpuStats {
    pub name: String,                     // CPU 型号名称
    pub cores: Vec<CpuCoreStats>,         // 每个核心的统计
    pub total_percent: f64,               // 总使用率（0.0 - 100.0）
    pub temp: f64,                        // CPU 温度 (celsius)
    pub core_temps: Vec<f64>,             // 每个核心的温度
    pub freq: u64,                        // 当前频率 (MHz)
    pub freq_range: (u64, u64),           // (最低, 最高) MHz
    pub watts: f64,                       // 功耗 (W)
    pub upper_graph_field: CpuField,      // 上图显示字段
    pub lower_graph_field: CpuField,      // 下图显示字段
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CpuField {
    Total,
    User,
    System,
    Idle,
    IOWait,
}

// ── 内存 ──

#[derive(Debug, Clone, Default)]
pub struct MemStats {
    pub total: u64,          // 总内存 (bytes)
    pub used: u64,
    pub free: u64,
    pub cached: u64,
    pub available: u64,
    pub swap_total: u64,
    pub swap_used: u64,
    pub swap_free: u64,
    pub zfs_arc: Option<u64>, // ZFS ARC (Linux only)
}

// ── 磁盘 ──

#[derive(Debug, Clone, Default)]
pub struct DiskStats {
    pub name: String,            // 设备名: "sda"
    pub mountpoint: String,      // 挂载点: "/"
    pub fstype: String,          // 文件系统: "ext4"
    pub total: u64,              // bytes
    pub used: u64,
    pub free: u64,
    pub used_percent: f64,
    pub io_read: u64,            // bytes/s
    pub io_write: u64,
    pub io_activity: f64,        // disk busy time %
    pub is_physical: bool,
}

// ── 网络 ──

#[derive(Debug, Clone, Default)]
pub struct NetStats {
    pub name: String,            // 接口名: "eth0"
    pub download: u64,           // bytes/s
    pub upload: u64,
    pub total_download: u64,     // 累计 (用于计算 rate)
    pub total_upload: u64,
    pub ip: Option<String>,
}

// ── 进程 ──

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
    pub children: Vec<Process>,   // 树形结构子进程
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

// ── GPU ──

#[derive(Debug, Clone, Default)]
pub struct GpuStats {
    pub index: usize,
    pub name: String,
    pub vendor: GpuVendor,
    pub utilization: f64,        // %
    pub memory_used: u64,        // bytes
    pub memory_total: u64,
    pub temperature: f64,
    pub power: f64,              // W
    pub core_clock: u64,         // MHz
    pub memory_clock: u64,
    pub fan_speed: f64,          // %
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GpuVendor {
    Nvidia,
    Amd,
    Intel,
    Unknown,
}

// ── 电池 ──

#[derive(Debug, Clone, Default)]
pub struct BatteryStats {
    pub name: String,
    pub status: BatteryStatus,
    pub percent: f64,
    pub time_remaining: Option<u64>, // seconds
    pub watts: f64,
    pub capacity: u64,           // mWh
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
```

### 3.2 采集器 Trait (`btop-core/src/collector.rs`)

```rust
use crate::types::SystemSnapshot;
use crate::error::CollectorError;

/// 平台无关的系统信息采集接口
pub trait SystemCollector: Send + Sync {
    /// 采集一次完整的系统快照
    fn collect(&self) -> Result<SystemSnapshot, CollectorError>;

    /// 采集器名称（用于日志）
    fn name(&self) -> &str;

    /// 是否支持电池信息
    fn has_battery(&self) -> bool {
        false
    }

    /// 是否支持 GPU 监控
    fn has_gpu(&self) -> bool {
        false
    }
}
```

### 3.3 错误类型 (`btop-core/src/error.rs`)

```rust
use thiserror::Error;

#[derive(Error, Debug)]
pub enum BtopError {
    // ── 采集错误 ──
    #[error("Failed to read {file}: {source}")]
    FileRead {
        file: String,
        #[source]
        source: std::io::Error,
    },

    #[error("Failed to parse {field} from {file}: raw='{raw}'")]
    ParseError {
        file: String,
        field: String,
        raw: String,
    },

    #[error("GPU library not found: {0}")]
    GpuLibNotFound(String),

    #[error("Sensor not available: {0}")]
    SensorNotAvailable(String),

    #[error("Process not found: PID {0}")]
    ProcessNotFound(u32),

    #[error("Platform not supported: {0}")]
    UnsupportedPlatform(String),

    // ── 配置错误 ──
    #[error("Config file not found: {path}")]
    ConfigNotFound { path: String },

    #[error("Config parse error: {0}")]
    ConfigParse(#[from] toml::de::Error),

    #[error("Config serialize error: {0}")]
    ConfigSerialize(#[from] toml::ser::Error),

    // ── UI 错误 ──
    #[error("Terminal error: {0}")]
    Terminal(#[from] std::io::Error),

    #[error("Terminal size too small: {w}x{h} (min: 80x24)")]
    TerminalTooSmall { w: u16, h: u16 },

    // ── 其他 ──
    #[error("{0}")]
    Other(String),
}

/// 采集器专用错误（不包含 UI/Config 错误）
pub type CollectorResult<T> = Result<T, CollectorError>;

#[derive(Error, Debug)]
pub enum CollectorError {
    #[error("{0}")]
    Btop(#[from] BtopError),
}
```

### 3.4 用户操作枚举 (`btop-core/src/input.rs`)

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    // ── 导航 ──
    Up,
    Down,
    Left,
    Right,
    PageUp,
    PageDown,
    Home,
    End,

    // ── 功能键 ──
    Quit,              // q / Ctrl+C
    Escape,            // Esc
    Help,              // h / ?
    Search,            // /

    // ── 菜单 ──
    MainMenu,          // m
    OptionsMenu,       // o
    SignalMenu,        // k（按住 Shift 时）或 s

    // ── 进程操作 ──
    KillProcess(u32),  // k + 确认
    FilterProcesses,   // f
    ToggleTree,        // t
    TogglePerCore,     // p
    SelectProcess(u32),
    ToggleProcessDetail,

    // ── 视图切换 ──
    ToggleCpu(u8),     // 1
    ToggleMemory(u8),  // 2
    ToggleNetwork(u8), // 3
    ToggleProcess(u8), // 4
    ToggleGpu(u8),     // 5-9
    ToggleBattery,     // 0

    // ── 排序 ──
    SortByCpu,
    SortByMemory,
    SortByPid,
    SortByName,
    SortByUser,
    SortByThreads,
    ToggleSortReverse,

    // ── 其他 ──
    PauseProcessList,  // Space
    Refresh,           // r
    NextPreset,
    PreviousPreset,
}
```

---

## 4. 数据采集层设计

### 4.1 平台条件编译入口 (`btop-collect/src/lib.rs`)

```rust
// 按平台条件编译对应的 mod，并导出统一的 Collector 类型
use btop_core::collector::SystemCollector;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "freebsd")]
mod freebsd;
#[cfg(target_os = "netbsd")]
mod netbsd;
#[cfg(target_os = "openbsd")]
mod openbsd;

/// 根据目标平台创建对应的采集器
pub fn create_collector() -> Box<dyn SystemCollector> {
    #[cfg(target_os = "linux")]
    {
        Box::new(
            linux::LinuxCollector::new()
                .with_gpu(linux::gpu::create_all())
        )
    }
    #[cfg(target_os = "macos")]
    { Box::new(macos::MacOsCollector::new()) }
    #[cfg(target_os = "freebsd")]
    { Box::new(freebsd::FreeBsdCollector::new()) }
    #[cfg(target_os = "netbsd")]
    { Box::new(netbsd::NetBsdCollector::new()) }
    #[cfg(target_os = "openbsd")]
    { Box::new(openbsd::OpenBsdCollector::new()) }
    #[cfg(not(any(
        target_os = "linux",
        target_os = "macos",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    )))]
    {
        compile_error!("Unsupported platform");
    }
}
```

### 4.2 Linux 采集器实现骨架 (`btop-collect/src/linux/mod.rs`)

```rust
use btop_core::types::SystemSnapshot;
use btop_core::collector::SystemCollector;
use btop_core::error::CollectorError;

pub mod cpu;
pub mod memory;
pub mod disks;
pub mod network;
pub mod processes;
pub mod sensors;
pub mod battery;
pub mod zfs;
pub mod gpu;

pub struct LinuxCollector {
    gpu_collectors: Vec<Box<dyn GpuCollector>>,
    // 缓存上一次的原始数据，用于计算差值（CPU ticks, 网络 bytes 等）
    previous_cpu_ticks: Mutex<Option<Vec<CpuRawTicks>>>,
    previous_net_bytes: Mutex<HashMap<String, NetRawBytes>>,
}

impl LinuxCollector {
    pub fn new() -> Self { /* ... */ }
    pub fn with_gpu(mut self, gpu: Vec<Box<dyn GpuCollector>>) -> Self {
        self.gpu_collectors = gpu;
        self
    }
}

impl SystemCollector for LinuxCollector {
    fn collect(&self) -> Result<SystemSnapshot, CollectorError> {
        Ok(SystemSnapshot {
            cpu: cpu::collect()?,
            memory: memory::collect()?,
            disks: disks::collect()?,
            network: network::collect()?,
            processes: processes::collect()?,
            gpus: gpu::collect_all(&self.gpu_collectors),
            battery: battery::collect_all()?,
            uptime: fs::read_to_string("/proc/uptime")?
                .split_whitespace()
                .next()
                .and_then(|s| s.parse().ok())
                .unwrap_or(0),
            timestamp: now(),
        })
    }

    fn name(&self) -> &str { "LinuxCollector" }
    fn has_battery(&self) -> bool { battery::is_available() }
    fn has_gpu(&self) -> bool { !self.gpu_collectors.is_empty() }
}
```

### 4.3 CPU 采集实现 (`btop-collect/src/linux/cpu.rs`)

```rust
use btop_core::types::{CpuStats, CpuCoreStats};
use btop_core::error::CollectorError;

pub fn collect() -> Result<CpuStats, CollectorError> {
    let stat = std::fs::read_to_string("/proc/stat")?;
    let cpu_info = std::fs::read_to_string("/proc/cpuinfo")?;

    let cores = parse_cpu_lines(&stat)?;
    let name = parse_cpu_name(&cpu_info);
    let temps = sensors::read_core_temps(&cores);
    let freq = read_cpu_freq()?;
    let watts = read_cpu_watts()?;

    let total_percent = calculate_cpu_percent(&cores);

    Ok(CpuStats {
        name,
        cores,
        total_percent,
        temp: temps.iter().sum::<f64>() / temps.len() as f64,
        core_temps: temps,
        freq,
        freq_range: read_freq_range()?,
        watts,
        ..Default::default()
    })
}

fn parse_cpu_lines(stat: &str) -> Result<Vec<CpuCoreStats>, CollectorError> {
    stat.lines()
        .filter(|l| l.starts_with("cpu") && !l.starts_with("cpu "))
        .enumerate()
        .map(|(id, line)| {
            let fields: Vec<u64> = line
                .split_whitespace()
                .skip(1)
                .map(|s| s.parse().unwrap_or(0))
                .collect();
            if fields.len() < 8 {
                return Err(CollectorError::from(BtopError::ParseError {
                    file: "/proc/stat".into(),
                    field: format!("cpu{}", id),
                    raw: line.into(),
                }));
            }
            Ok(CpuCoreStats {
                id,
                user: fields[0] as f64,
                nice: fields[1] as f64,
                system: fields[2] as f64,
                idle: fields[3] as f64,
                iowait: fields[4] as f64,
                irq: fields[5] as f64,
                softirq: fields[6] as f64,
                steal: fields[7] as f64,
                temp: 0.0,
            })
        })
        .collect()
}
```

### 4.4 GPU 采集 (`btop-collect/src/linux/gpu/mod.rs`)

```rust
use btop_core::types::GpuStats;

/// GPU 采集器 trait（系统采集器内部使用）
pub(super) trait GpuCollector: Send + Sync {
    fn collect(&self) -> Option<Vec<GpuStats>>;
    fn vendor(&self) -> GpuVendor;
    fn name(&self) -> &str;
}

pub mod nvidia;
pub mod amd;
pub mod intel;

/// 创建所有可用的 GPU 采集器，不可用的将被静默跳过
pub(super) fn create_all() -> Vec<Box<dyn GpuCollector>> {
    let mut collectors: Vec<Box<dyn GpuCollector>> = vec![];

    // Nvidia → 尝试加载 libnvidia-ml.so
    if let Ok(nv) = nvidia::NvidiaCollector::try_new() {
        collectors.push(Box::new(nv));
    }

    // AMD → 尝试加载 librocm_smi64.so
    if let Ok(amd) = amd::AmdCollector::try_new() {
        collectors.push(Box::new(amd));
    }

    // Intel → 检查 /sys/class/drm 是否存在
    if let Ok(intel) = intel::IntelCollector::try_new() {
        collectors.push(Box::new(intel));
    }

    collectors
}

pub(super) fn collect_all(collectors: &[Box<dyn GpuCollector>]) -> Vec<GpuStats> {
    collectors.iter().flat_map(|c| c.collect().unwrap_or_default()).collect()
}
```

---

## 5. UI 层设计

### 5.1 应用主循环 (`btop-ui/src/app.rs`)

```rust
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;
use ratatui::prelude::*;
use crossterm::event::{self, Event, KeyCode};

use btop_core::types::SystemSnapshot;
use btop_core::config::Config;
use btop_input::action::Action;
use btop_input::keyboard::map_event_to_action;

use crate::draw;
use crate::theme::ThemeManager;

pub struct App {
    config: Config,
    theme: ThemeManager,
    snapshot: Arc<RwLock<SystemSnapshot>>,

    // 内部状态
    should_quit: bool,
    current_preset: u8,
    sort_field: SortField,
    sort_reversed: bool,
    tree_mode: bool,
    process_view_paused: bool,
    selected_process_pid: Option<u32>,
    active_menu: Option<MenuState>,
}

impl App {
    pub async fn run(config: Config) -> Result<(), BtopError> {
        let mut terminal = ratatui::init();
        let snapshot = Arc::new(RwLock::new(SystemSnapshot::default()));
        let running = Arc::new(AtomicBool::new(true));

        // 启动采集后台任务
        let collector = create_collector();
        let snap_ref = snapshot.clone();
        let run_ref = running.clone();
        let update_ms = config.update_ms;
        tokio::spawn(async move {
            collection_loop(snap_ref, collector, run_ref, update_ms).await;
        });

        let mut app = Self::new(config, snapshot.clone());
        let result = app.main_loop(&mut terminal, running).await;

        ratatui::restore();
        result
    }

    async fn main_loop(
        &mut self,
        terminal: &mut Terminal<CrosstermBackend<Stdout>>,
        running: Arc<AtomicBool>,
    ) -> Result<(), BtopError> {
        loop {
            // ── 渲染帧 ──
            terminal.draw(|frame| {
                self.render(frame);
            })?;

            // ── 事件处理（应用当前 update_ms 作为超时） ──
            if event::poll(Duration::from_millis(50))? {
                if let Event::Key(key) = event::read()? {
                    match map_event_to_action(&key, &self.config) {
                        Action::Quit => break,
                        action => self.handle_action(action),
                    }
                }
                if let Event::Mouse(mouse) = event::read()? {
                    self.handle_mouse(mouse);
                }
                if let Event::Resize(_, _) = event::read()? {
                    // 终端大小变化 → 下一帧自动适配
                }
            }

            if self.should_quit {
                break;
            }

            // 读取最新采集数据（非阻塞）
            if let Ok(current) = self.snapshot.try_read() {
                // 数据由 collection_loop 自动更新
            }
        }

        running.store(false, Ordering::SeqCst);
        Ok(())
    }
}
```

### 5.2 整体布局编排 (`btop-ui/src/draw.rs`)

```rust
use ratatui::prelude::*;
use ratatui::layout::{Constraint, Direction, Layout, Rect};

use crate::App;
use crate::widgets::*;

impl App {
    pub fn render(&self, frame: &mut Frame) {
        let area = frame.area();

        // ── 根据 preset 决定哪些 box 显示 ──
        let show_cpu = self.shown_boxes.contains(&BoxType::Cpu);
        let show_mem = self.shown_boxes.contains(&BoxType::Memory);
        let show_net = self.shown_boxes.contains(&BoxType::Network);
        let show_proc = self.shown_boxes.contains(&BoxType::Process);
        let show_gpu = self.shown_boxes.iter().filter(|b| matches!(b, BoxType::Gpu(_))).count();

        // ── 垂直分割: 顶部(统计数据) + 底部(进程列表) ──
        let snapshot = self.snapshot.blocking_read();

        if self.config.cpu_bottom {
            // CPU 在底部
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(if show_mem && !self.config.mem_below_net { 6 } else { 0 }),
                    Constraint::Length(if show_net { 6 } else { 0 }),
                    Constraint::Length(if show_mem && self.config.mem_below_net { 6 } else { 0 }),
                    Constraint::Min(10), // 进程列表
                    Constraint::Length(if show_cpu { 8 + show_gpu * 8 } else { 0 }),
                ])
                .split(area);
            // ...
        } else {
            // 标准布局（CPU 在顶部）
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(if show_cpu { 8 + show_gpu * 8 } else { 0 }),
                    Constraint::Length(if show_mem && !self.config.mem_below_net { 6 } else { 0 }),
                    Constraint::Length(if show_net { 6 } else { 0 }),
                    Constraint::Length(if show_mem && self.config.mem_below_net { 6 } else { 0 }),
                    Constraint::Min(10), // 进程列表
                ])
                .split(area);

            let mut chunk_idx = 0;

            if show_cpu {
                let cpu_area = chunks[chunk_idx];
                if show_gpu > 0 {
                    // CPU 和 GPU 并排
                    let cpu_gpu_layout = Layout::default()
                        .direction(Direction::Horizontal)
                        .constraints(vec![Constraint::Ratio(1, 2); show_gpu + 1])
                        .split(cpu_area);
                    cpu_box::render(frame, cpu_gpu_layout[0], &snapshot.cpu, &self.theme);
                    for (i, gpu) in snapshot.gpus.iter().enumerate() {
                        gpu_box::render(frame, cpu_gpu_layout[i + 1], gpu, &self.theme);
                    }
                } else {
                    cpu_box::render(frame, cpu_area, &snapshot.cpu, &self.theme);
                }
                chunk_idx += 1;
            }
            // ... 后续渲染 memory, network, process boxes
        }

        // ── 菜单层（最高优先级渲染） ──
        if let Some(menu) = &self.active_menu {
            menus::render_menu(frame, menu, &self.theme);
        }
    }
}
```

### 5.3 图表组件 (`btop-ui/src/widgets/graph.rs`)

```rust
use ratatui::prelude::*;
use ratatui::widgets::canvas::{Canvas, Line};
use ratatui::symbols;

/// 图表符号类型（对应原项目 graph_symbol 配置）
#[derive(Debug, Clone, Copy)]
pub enum GraphSymbol {
    Braille,   // ░░▒▓█（最高分辨率）
    Block,     // ░░▒▓█（中等分辨率）
    Tty,       // ::||8（最低分辨率，兼容 TTY）
}

/// 图表渲染器
pub struct Graph {
    data: Vec<f64>,        // 历史数据点 [0.0 - 100.0]
    symbol: GraphSymbol,
    color: Color,
    width: usize,
    height: usize,
}

impl Graph {
    pub fn new(width: usize, height: usize) -> Self { /* ... */ }
    pub fn push(&mut self, value: f64) { /* ... */ }
    pub fn render(&self, frame: &mut Frame, area: Rect) {
        match self.symbol {
            GraphSymbol::Braille => self.render_braille(frame, area),
            GraphSymbol::Block => self.render_block(frame, area),
            GraphSymbol::Tty => self.render_tty(frame, area),
        }
    }

    fn render_braille(&self, frame: &mut Frame, area: Rect) {
        // Braille 字符编码：
        // 每个字符 2x4 像素 = 8 个点
        // Unicode 范围 U+2800 - U+28FF
        // 对应原项目 btop_draw.cpp 中的 Braille 渲染逻辑
        // ...
    }
}
```

---

## 6. 菜单系统设计

### 6.1 菜单状态机 (`btop-ui/src/menus/menu.rs`)

```rust
use btop_core::input::Action;

/// 菜单系统状态机
#[derive(Debug, Clone)]
pub enum MenuState {
    MainMenu(MainMenu),
    OptionsMenu(OptionsMenu),
    HelpMenu(HelpMenu),
    SignalMenu { pid: u32, selected: usize },
    ConfirmQuit,
}

pub enum MenuResult {
    None,                   // 菜单保持打开
    Close,                  // 关闭菜单
    ApplyAction(Action),    // 执行具体操作
}

/// 所有菜单实现的通用 trait
pub trait PopupMenu {
    fn render(&self, frame: &mut Frame, area: Rect, theme: &ThemeManager);
    fn handle_action(&mut self, action: Action) -> MenuResult;
    fn handle_mouse(&mut self, mouse: MouseEvent) -> MenuResult;
}
```

### 6.2 主菜单 (`btop-ui/src/menus/main_menu.rs`)

```rust
use ratatui::widgets::{List, ListItem, Block};

#[derive(Debug, Clone)]
pub struct MainMenu {
    items: Vec<String>,
    selected: usize,
}

impl MainMenu {
    pub fn new() -> Self {
        Self {
            items: vec![
                "Options".into(),
                "Help".into(),
                "Quit".into(),
            ],
            selected: 0,
        }
    }
}

impl PopupMenu for MainMenu {
    fn render(&self, frame: &mut Frame, area: Rect, theme: &ThemeManager) {
        let items: Vec<ListItem> = self.items.iter()
            .enumerate()
            .map(|(i, text)| {
                if i == self.selected {
                    ListItem::new(format!("> {}", text))
                        .style(theme.selected_style())
                } else {
                    ListItem::new(format!("  {}", text))
                }
            })
            .collect();

        let list = List::new(items)
            .block(Block::bordered().title(" Menu "));

        // 居中弹出
        let popup_area = centered_rect(30, self.items.len() as u16 + 2, area);
        frame.render_widget(Clear, popup_area);
        frame.render_widget(list, popup_area);
    }

    fn handle_action(&mut self, action: Action) -> MenuResult {
        match action {
            Action::Up => { self.selected = self.selected.saturating_sub(1); MenuResult::None }
            Action::Down => { self.selected = (self.selected + 1).min(self.items.len() - 1); MenuResult::None }
            Action::Escape => MenuResult::Close,
            Action::Quit => MenuResult::ApplyAction(Action::Quit),
            _ => MenuResult::None,
        }
    }

    // ...
}
```

---

## 7. 主题系统设计

### 7.1 主题数据结构 (`btop-core/src/theme.rs`)

```rust
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 主题文件解析结果（兼容 bashtop/bpytop/btop .theme 格式）
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Theme {
    pub name: String,
    /// 调色板：键为颜色名，值为 RGB 三元组 "#RRGGBB"
    pub colors: HashMap<String, String>,
    /// 颜色映射：语义名称 → 调色板键名
    #[serde(default)]
    pub mappings: HashMap<String, String>,
}

/// 编译时嵌入的默认主题
pub const DEFAULT_THEME: &str = include_str!("../../themes/default.theme");
pub const TTY_THEME: &str = include_str!("../../themes/tty.theme");
```

### 7.2 主题管理器 (`btop-ui/src/theme.rs`)

```rust
use btop_core::theme::Theme;
use ratatui::style::{Color, Modifier, Style};

pub struct ThemeManager {
    current: Theme,
    /// 解析后的 Ratatui 颜色缓存
    color_cache: HashMap<String, Color>,
    tty_mode: bool,
    low_color: bool,
}

impl ThemeManager {
    /// 加载主题：优先级 user 目录 > system 目录 > 内置默认
    pub fn load(theme_name: &str, tty_mode: bool, low_color: bool) -> Self {
        if tty_mode {
            return Self::tty();
        }
        let theme = Self::find_theme(theme_name).unwrap_or_else(|| Self::default_theme());
        Self::from_theme(theme, low_color)
    }

    fn from_theme(theme: Theme, low_color: bool) -> Self {
        let mut cache = HashMap::new();
        for (name, hex) in &theme.colors {
            cache.insert(name.clone(), Self::parse_color(hex, low_color));
        }
        Self {
            current: theme,
            color_cache: cache,
            tty_mode: false,
            low_color,
        }
    }

    fn parse_color(hex: &str, low_color: bool) -> Color {
        if hex.is_empty() { return Color::Reset; }
        let hex = hex.trim_start_matches('#');
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&hex[0..2], 16),
            u8::from_str_radix(&hex[2..4], 16),
            u8::from_str_radix(&hex[4..6], 16),
        ) {
            if low_color {
                Self::truecolor_to_256(r, g, b)
            } else {
                Color::Rgb(r, g, b)
            }
        } else {
            Color::Reset
        }
    }

    /// 24-bit → 256 色降级（6x6x6 色彩立方体）
    fn truecolor_to_256(r: u8, g: u8, b: u8) -> Color {
        // 对应原项目 btop_draw.cpp 中的 hex_to_color 256 色模式
        if r == g && g == b {
            // 灰度轴
            let gray = (r as u32 * 25 / 255) as u8;
            Color::Indexed(232 + gray)
        } else {
            let r6 = (r as u32 * 6 / 256) as u8;
            let g6 = (g as u32 * 6 / 256) as u8;
            let b6 = (b as u32 * 6 / 256) as u8;
            Color::Indexed(16 + 36 * r6 + 6 * g6 + b6)
        }
    }

    // ── 语义颜色查询 ──

    /// 根据语义名称获取样式，例如 "main_fg" → 前景色
    pub fn style(&self, semantic: &str) -> Style {
        let color_key = self.current.mappings
            .get(semantic)
            .cloned()
            .unwrap_or_else(|| semantic.to_string());

        let fg = self.color_cache.get(&color_key).copied();
        Style::default().fg(fg)
    }

    pub fn selected_style(&self) -> Style {
        self.style("selected_bg").add_modifier(Modifier::BOLD)
    }
}
```

---

## 8. 配置系统设计

### 8.1 配置结构 (`btop-core/src/config.rs`)

```rust
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    // ── 外观 ──
    #[serde(default = "default_color_theme")]
    pub color_theme: String,
    #[serde(default = "default_true")]
    pub theme_background: bool,
    #[serde(default = "default_true")]
    pub truecolor: bool,
    #[serde(default)]
    pub force_tty: bool,
    #[serde(default)]
    pub vim_keys: bool,
    #[serde(default = "default_true")]
    pub rounded_corners: bool,
    #[serde(default = "default_true")]
    pub terminal_sync: bool,

    // ── 图表 ──
    #[serde(default = "default_graph_symbol")]
    pub graph_symbol: GraphSymbol,
    #[serde(default)]
    pub graph_symbol_cpu: String,
    #[serde(default)]
    pub graph_symbol_mem: String,
    #[serde(default)]
    pub graph_symbol_net: String,
    #[serde(default)]
    pub graph_symbol_proc: String,

    // ── Box 显示 ──
    #[serde(default = "default_shown_boxes")]
    pub shown_boxes: String,
    #[serde(default = "default_update_ms")]
    pub update_ms: u64,
    #[serde(default)]
    pub presets: String,

    // ── 进程 ──
    #[serde(default = "default_proc_sorting")]
    pub proc_sorting: String,
    #[serde(default)]
    pub proc_reversed: bool,
    #[serde(default)]
    pub proc_tree: bool,
    #[serde(default = "default_true")]
    pub proc_colors: bool,
    #[serde(default = "default_true")]
    pub proc_gradient: bool,
    #[serde(default)]
    pub proc_per_core: bool,
    #[serde(default = "default_true")]
    pub proc_mem_bytes: bool,
    #[serde(default = "default_true")]
    pub proc_cpu_graphs: bool,
    #[serde(default)]
    pub proc_left: bool,

    // ── CPU ──
    #[serde(default = "default_cpu_graph_upper")]
    pub cpu_graph_upper: String,
    #[serde(default = "default_cpu_graph_lower")]
    pub cpu_graph_lower: String,
    #[serde(default = "default_true")]
    pub cpu_invert_lower: bool,
    #[serde(default)]
    pub cpu_single_graph: bool,
    #[serde(default)]
    pub cpu_bottom: bool,
    #[serde(default = "default_true")]
    pub show_uptime: bool,
    #[serde(default = "default_true")]
    pub show_cpu_watts: bool,
    #[serde(default = "default_true")]
    pub check_temp: bool,
    #[serde(default)]
    pub cpu_sensor: String,
    #[serde(default = "default_true")]
    pub show_coretemp: bool,
    #[serde(default)]
    pub show_cpu_freq: bool,
    #[serde(default = "default_temp_scale")]
    pub temp_scale: TempScale,
    #[serde(default)]
    pub base_10_sizes: bool,
    #[serde(default)]
    pub clock_format: String,

    // ── 内存 ──
    #[serde(default = "default_true")]
    pub mem_graphs: bool,
    #[serde(default)]
    pub mem_below_net: bool,
    #[serde(default = "default_true")]
    pub zfs_arc_cached: bool,
    #[serde(default = "default_true")]
    pub show_swap: bool,
    #[serde(default = "default_true")]
    pub swap_disk: bool,

    // ── 磁盘 ──
    #[serde(default = "default_true")]
    pub show_disks: bool,
    #[serde(default = "default_true")]
    pub only_physical: bool,
    #[serde(default = "default_true")]
    pub use_fstab: bool,
    #[serde(default)]
    pub disk_free_priv: bool,
    #[serde(default = "default_true")]
    pub show_io_stat: bool,
    #[serde(default)]
    pub io_mode: bool,
    #[serde(default)]
    pub io_graph_combined: bool,
    #[serde(default)]
    pub io_graph_speeds: String,
    #[serde(default)]
    pub disks_filter: String,

    // ── 网络 ──
    #[serde(default = "default_net_download")]
    pub net_download: u64,
    #[serde(default = "default_net_upload")]
    pub net_upload: u64,
    #[serde(default = "default_true")]
    pub net_auto: bool,
    #[serde(default = "default_true")]
    pub net_sync: bool,
    #[serde(default)]
    pub net_iface: String,

    // ── 电池 ──
    #[serde(default = "default_true")]
    pub show_battery: bool,
    #[serde(default)]
    pub selected_battery: String,
    #[serde(default = "default_true")]
    pub show_battery_watts: bool,

    // ── 日志 ──
    #[serde(default = "default_log_level")]
    pub log_level: String,

    // ── 非 TOML 字段（运行时设置） ──
    #[serde(skip)]
    pub config_path: Option<PathBuf>,
}

// ── 默认值函数 ──
fn default_true() -> bool { true }
fn default_color_theme() -> String { "Default".into() }
fn default_graph_symbol() -> String { "braille".into() }
fn default_shown_boxes() -> String { "cpu mem net proc".into() }
fn default_update_ms() -> u64 { 2000 }
fn default_proc_sorting() -> String { "cpu lazy".into() }
fn default_temp_scale() -> TempScale { TempScale::Celsius }
fn default_log_level() -> String { "WARNING".into() }
fn default_cpu_graph_upper() -> String { "Auto".into() }
fn default_cpu_graph_lower() -> String { "Auto".into() }
fn default_net_download() -> u64 { 100 }
fn default_net_upload() -> u64 { 100 }

impl Config {
    /// 按优先级加载配置文件：--config 参数 > XDG 目录 > 默认值
    pub fn load(cli_path: Option<PathBuf>) -> Result<Self, BtopError> {
        if let Some(path) = cli_path {
            return Self::from_file(&path);
        }
        for dir in Self::search_dirs() {
            let path = dir.join("btop.conf");
            if path.exists() {
                return Self::from_file(&path);
            }
        }
        // 无配置文件时使用默认值
        Ok(Self::default())
    }

    fn from_file(path: &Path) -> Result<Self, BtopError> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| BtopError::FileRead {
                file: path.display().to_string(),
                source: e,
            })?;
        let mut config: Self = toml::from_str(&content)?;
        config.config_path = Some(path.to_path_buf());
        Ok(config)
    }

    fn search_dirs() -> Vec<PathBuf> {
        let mut dirs = Vec::new();
        if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
            dirs.push(PathBuf::from(xdg).join("btop"));
        }
        if let Ok(home) = std::env::var("HOME") {
            dirs.push(PathBuf::from(home).join(".config/btop"));
        }
        dirs
    }

    /// 保存配置到文件（Options 菜单修改后调用）
    pub fn save(&self) -> Result<(), BtopError> {
        let path = self.config_path.as_ref()
            .unwrap_or(&Self::search_dirs()
                .first()
                .map(|d| d.join("btop.conf"))
                .unwrap_or_else(|| PathBuf::from("btop.conf")));

        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content = toml::to_string_pretty(self)?;
        std::fs::write(path, content)?;
        Ok(())
    }
}
```

---

## 9. 并发与事件循环

### 9.1 数据流

```
┌──────────────┐    tokio::spawn     ┌──────────────────┐
│  main.rs     │ ──────────────────→ │  collection_loop  │
│  tokio::main │                     │  (独立 task)       │
└──────┬───────┘                     │                   │
       │                             │  每 update_ms:    │
       │ 启动主循环                    │  1. collector.collect()
       ▼                             │  2. stats.write() │
┌──────────────┐                     └────────┬─────────┘
│  app.main_   │                              │
│  loop()      │◄──── Arc<RwLock<Snapshot>> ──┘
│              │       只读访问
│  每帧 (~50ms):│
│  1. poll 输入 │
│  2. 读 snapshot
│  3. render() │
│  4. draw()   │
└──────────────┘
```

### 9.2 采集循环实现

```rust
use tokio::time::{interval, Duration, MissedTickBehavior};

async fn collection_loop(
    snapshot: Arc<RwLock<SystemSnapshot>>,
    collector: Box<dyn SystemCollector>,
    running: Arc<AtomicBool>,
    update_ms: u64,
) {
    let mut ticker = interval(Duration::from_millis(update_ms));
    ticker.set_missed_tick_behavior(MissedTickBehavior::Skip); // 落后则跳过

    while running.load(Ordering::Relaxed) {
        ticker.tick().await;
        match collector.collect() {
            Ok(new_snapshot) => {
                *snapshot.write().await = new_snapshot;
            }
            Err(e) => {
                tracing::warn!("Collection error: {}", e);
                // 不中断循环，继续采集
            }
        }
    }

    tracing::info!("Collection loop stopped");
}
```

---

## 10. 平台适配策略

### 10.1 策略分层

| 层级 | 策略 | 示例 |
|------|------|------|
| **L1: sysinfo** | 优先使用，覆盖 80% 通用场景 | `System::cpu_usage()`, `Networks::iter()` |
| **L2: 直接读取** | `sysinfo` 无法满足的精细需求 | `/proc/stat` 原始 ticks, `/sys/class/hwmon/*/temp*_input` |
| **L3: nix 系统调用** | POSIX API 封装 | `sysctl()`, `kill()`, `ioctl()` |
| **L4: FFI** | 调用平台专属 C 库 | IOKit (macOS), kvm (BSD), NVML (NVIDIA) |

### 10.2 条件编译示例 (`btop-ui/src/lib.rs`)

```rust
// 不同平台的终端能力检测
#[cfg(target_os = "linux")]
fn check_terminal_capabilities() -> TerminalCaps {
    TerminalCaps {
        truecolor: true,
        sync_support: true,
        braille_support: true,
    }
}

#[cfg(target_os = "macos")]
fn check_terminal_capabilities() -> TerminalCaps {
    // macOS Terminal.app 不完全支持某些特性
    TerminalCaps { /* ... */ }
}
```

---

## 11. Cargo.toml 完整配置

### 11.1 `btop-core/Cargo.toml`

```toml
[package]
name = "btop-core"
version.workspace = true
edition.workspace = true

[dependencies]
serde = { workspace = true }
toml = { workspace = true }
thiserror = { workspace = true }
tracing = { workspace = true }
dirs = "6"
unicode-width = "0.2"
chrono = { version = "0.4", features = ["serde"] }
humantime = "2"
bytesize = { version = "1", features = ["serde"] }
```

### 11.2 `btop-collect/Cargo.toml`

```toml
[package]
name = "btop-collect"
version.workspace = true
edition.workspace = true

[dependencies]
btop-core = { path = "../btop-core" }
sysinfo = "0.33"
nix = { version = "0.29", features = ["signal", "process", "fs", "ioctl"] }
tracing = { workspace = true }

# GPU 支持
[target.'cfg(all(target_os = "linux", target_arch = "x86_64"))'.dependencies]
nvml-wrapper = "0.10"
libloading = "0.8"
```

### 11.3 `btop-ui/Cargo.toml`

```toml
[package]
name = "btop-ui"
version.workspace = true
edition.workspace = true

[dependencies]
btop-core = { path = "../btop-core" }
btop-input = { path = "../btop-input" }
ratatui = { workspace = true }
crossterm = { workspace = true }
tokio = { workspace = true }
tracing = { workspace = true }

[target.'cfg(target_os = "linux")'.dependencies]
# Linux 特定 UI 依赖（无额外依赖）
```

### 11.4 `btop-input/Cargo.toml`

```toml
[package]
name = "btop-input"
version.workspace = true
edition.workspace = true

[dependencies]
btop-core = { path = "../btop-core" }
crossterm = { workspace = true }
```

### 11.5 `btop-app/Cargo.toml`

```toml
[package]
name = "btop"
version.workspace = true
edition.workspace = true

[[bin]]
name = "btop"
path = "src/main.rs"

[dependencies]
btop-core = { path = "../btop-core" }
btop-collect = { path = "../btop-collect" }
btop-ui = { path = "../btop-ui" }
btop-input = { path = "../btop-input" }
tokio = { workspace = true }
clap = { version = "4", features = ["derive"] }
tracing = { workspace = true }
tracing-subscriber = { workspace = true }
tracing-appender = "0.2"
```

---

## 12. 实现优先级与里程碑

### M1: 脚手架（1-2 周）

- [ ] `cargo init` workspace, 配置 `Cargo.toml` 所有 crate
- [ ] `btop-core`: 所有数据类型定义 (`types.rs`, `error.rs`, `config.rs`, `theme.rs`)
- [ ] `btop-core`: `Collector` trait 定义
- [ ] `btop-app`: `clap` CLI 参数解析, `tracing` 日志初始化
- [ ] `btop-input`: `Action` 枚举 + 键盘映射骨架
- [ ] CI: GitHub Actions 基础构建流程

### M2: Linux 采集器（2-3 周）

- [ ] `btop-collect/linux/cpu.rs`: `/proc/stat` 解析
- [ ] `btop-collect/linux/memory.rs`: `/proc/meminfo` 解析
- [ ] `btop-collect/linux/disks.rs`: `/proc/diskstats` 解析
- [ ] `btop-collect/linux/network.rs`: `/proc/net/dev` 解析, 速率计算
- [ ] `btop-collect/linux/processes.rs`: `/proc/pid/*` 遍历 + 树形结构
- [ ] `btop-collect/linux/sensors.rs`: `/sys/class/hwmon` 温度
- [ ] `btop-collect/linux/battery.rs`: `/sys/class/power_supply`
- [ ] 集成测试: 采集结果正确性验证

### M3: 核心 UI（2-3 周）

- [ ] `btop-ui/app.rs`: ratatui + crossterm 主循环
- [ ] `btop-ui/draw.rs`: 整体布局编排
- [ ] `btop-ui/widgets/graph.rs`: Braille/Block/TTY 图表组件
- [ ] `btop-ui/widgets/cpu_box.rs`: CPU Box（含 per-core 柱状图）
- [ ] `btop-ui/widgets/mem_box.rs`: 内存 Box（含 swap）
- [ ] `btop-ui/widgets/net_box.rs`: 网络 Box
- [ ] `btop-ui/widgets/proc_box.rs`: 进程列表（排序、树形、详细视图）
- [ ] `btop-ui/theme.rs`: 主题加载 + 颜色解析
- [ ] 端到端: 程序启动 → 显示 CPU/Memory/Network/Process

### M4: 菜单与交互（1-2 周）

- [ ] `btop-ui/menus/menu.rs`: 弹窗框架（居中、Esc 关闭）
- [ ] `btop-ui/menus/main_menu.rs`: 主菜单
- [ ] `btop-ui/menus/options_menu.rs`: 选项菜单（动态生成配置项）
- [ ] `btop-ui/menus/help_menu.rs`: 帮助菜单
- [ ] `btop-input/keyboard.rs`: 完整键盘映射（含 vim 模式）
- [ ] `btop-input/mouse.rs`: 鼠标点击区域检测

### M5: GPU 监控（1 周）

- [ ] `btop-collect/linux/gpu/nvidia.rs`: NVML 动态加载 + 指标采集
- [ ] `btop-collect/linux/gpu/amd.rs`: ROCm SMI FFI 绑定
- [ ] `btop-collect/linux/gpu/intel.rs`: sysfs DRM 信息读取
- [ ] `btop-ui/widgets/gpu_box.rs`: GPU Box 渲染

### M6: 跨平台与打包（2-3 周）

- [ ] `btop-collect/macos/`: macOS 采集实现（IOKit FFI + sysctl）
- [ ] `btop-collect/freebsd/`: FreeBSD 采集实现（kvm + devstat + sysctl）
- [ ] `btop-collect/openbsd/`: OpenBSD 采集实现
- [ ] `btop-collect/netbsd/`: NetBSD 采集实现
- [ ] `scripts/static-build.sh`: `cargo-zigbuild` 全平台静态编译
- [ ] Homebrew formula / Snapcraft / PKGBUILD
- [ ] 全平台 CI: Linux / macOS / FreeBSD / NetBSD / OpenBSD

### M7: 打磨与发布（1 周）

- [ ] 性能分析: `cargo flamegraph` 找出瓶颈
- [ ] 单元测试 + 集成测试覆盖率 > 70%
- [ ] `cargo clippy -- -D warnings` 零警告
- [ ] `cargo audit` 安全审计
- [ ] README 文档 + 截图
- [ ] Release v2.0.0

---

## 附录：与原项目关键模块映射

| 原项目 (C++) | Rust 对应 | 行数缩减预估 |
|-------------|-----------|-------------|
| `btop_draw.cpp` (~3000 行) | `btop-ui/widgets/*` (~600 行) | **-80%** |
| `btop_config.cpp` (~800 行) | `btop-core/src/config.rs` (~250 行) | **-70%** |
| `btop_input.cpp` (~600 行) | `btop-input/*` (~250 行) | **-60%** |
| `btop_tools.cpp` (~1500 行) | `btop-core/src/util.rs` (~400 行) | **-73%** |
| `btop_menu.cpp` (~1200 行) | `btop-ui/menus/*` (~500 行) | **-58%** |
| `btop_theme.cpp` (~600 行) | `btop-ui/src/theme.rs` (~200 行) | **-67%** |
| `btop_log.cpp` (~200 行) | `tracing` config (~30 行) | **-85%** |
| `btop_collect.cpp` × 5 平台 (~4000 行) | `btop-collect/*` (~3000 行) | **-25%** |
| 其他 (~5200 行) | 对应模块 (~3500 行) | **-33%** |
| **总计 ~15,000 行** | **~8,700 行** | **~ -42%** |
