# btop Rust 重写技术栈方案

## 目录

1. [终端 UI 渲染](#1-终端-ui-渲染)
2. [系统信息采集](#2-系统信息采集)
3. [GPU 监控](#3-gpu-监控)
4. [构建与项目管理](#4-构建与项目管理)
5. [配置与数据](#5-配置与数据)
6. [并发模型](#6-并发模型)
7. [错误处理与日志](#7-错误处理与日志)
8. [其他工具 Crate](#8-其他工具-crate)
9. [技术栈总览](#9-技术栈总览)
10. [与原项目对比](#10-与原项目对比)

---

## 1. 终端 UI 渲染

| Crate | 用途 | 对应原项目 |
|-------|------|-----------|
| **[ratatui](https://crates.io/crates/ratatui)** | TUI 框架，提供布局/组件/样式系统 | `btop_draw.cpp`（~3000 行手工 ANSI 渲染） |
| **[crossterm](https://crates.io/crates/crossterm)** | 跨平台终端控制（光标/颜色/事件/同步输出） | ANSI 转义序列手动控制 |
| **[unicode-width](https://crates.io/crates/unicode-width)** | Unicode 字符宽度计算 | `widechar_width.hpp` |

### 选型理由

`ratatui` 是 Rust 生态最成熟的 TUI 框架，提供声明式 Widget/布局/事件循环抽象。预计可将原项目 `btop_draw.cpp` 的 ~3000 行手工 ANSI 代码缩减到 ~500 行。

`crossterm` 作为后端提供：
- 24-bit 真彩色 + 256 色降级
- 鼠标事件解析
- 终端同步输出（减少闪烁）
- Windows/Linux/macOS 跨平台兼容

### 示例：CPU Box Widget

```rust
use ratatui::{
    layout::Rect,
    widgets::{Block, Borders, Gauge, Paragraph},
    Frame,
};

fn render_cpu_box(frame: &mut Frame, area: Rect, cpu_percent: f64) {
    let block = Block::default()
        .title(" CPU ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    let gauge = Gauge::default()
        .block(block)
        .gauge_style(Style::default().fg(Color::Green))
        .percent(cpu_percent as u16);
    frame.render_widget(gauge, area);
}
```

---

## 2. 系统信息采集

| Crate | 用途 | 对应原项目 |
|-------|------|-----------|
| **[sysinfo](https://crates.io/crates/sysinfo)** | 跨平台 CPU/内存/磁盘/网络/进程信息 | `btop_collect.cpp` 各平台实现 |
| 直接读 `/proc` / `/sys` | Linux 精细控制（GPU 温度、CPU 频率等） | `/proc/stat`, `/proc/meminfo`, `/sys/class/...` |
| **[nix](https://crates.io/crates/nix)** | Unix 系统调用（signal, sysctl 等） | `kill()`, `sysctl()` 等 POSIX 调用 |

### 选型理由

`sysinfo` 覆盖约 80% 的通用系统信息需求，但 btop 有大量精细读取需求：

- Per-core CPU 温度
- ZFS ARC 缓存统计
- Battery wattage（功耗）
- Disk I/O 繁忙率
- CPU 频率范围检测

这些仍需要平台特定的 `/proc`/`/sys` 直接读取，Rust 的 `std::fs::read_to_string` 和 `std::fs::read` 完全可以胜任。

### 平台抽象

```rust
// 条件编译替代原项目的目录隔离
#[cfg(target_os = "linux")]
mod linux;

#[cfg(target_os = "macos")]
mod macos;

#[cfg(target_os = "freebsd")]
mod freebsd;

// 统一 trait 接口
trait SystemCollector {
    fn collect_cpu(&self) -> CpuStats;
    fn collect_memory(&self) -> MemStats;
    fn collect_disks(&self) -> Vec<DiskStats>;
    fn collect_network(&self) -> NetStats;
    fn collect_processes(&self) -> Vec<Process>;
}
```

---

## 3. GPU 监控

| GPU | Crate | 加载方式 |
|-----|-------|----------|
| **NVIDIA** | **[nvml-wrapper](https://crates.io/crates/nvml-wrapper)** | `libloading` 动态加载 `libnvidia-ml.so` |
| **AMD** | 自写 FFI 绑定（ROCm SMI C API） | `libloading` 动态加载或静态链接 |
| **Intel** | 直接读 sysfs（`/sys/class/drm/...`） | 纯文件读取，无库依赖 |

### NVIDIA 示例

```rust
use nvml_wrapper::Nvml;

fn collect_nvidia_gpu() -> Result<GpuStats, GpuError> {
    let nvml = Nvml::init()?;
    let device = nvml.device_by_index(0)?;

    Ok(GpuStats {
        utilization: device.utilization_rates()?.gpu,
        memory_used: device.memory_info()?.used,
        temperature: device.temperature(TemperatureSensor::Gpu)?,
        power: device.power_usage()? as f64 / 1000.0,
        clock_speed: device.clock_info(Clock::Graphics)?,
    })
}
```

### AMD（ROCm SMI）FFI 方案

```rust
use libloading::{Library, Symbol};

type RsmiInitFn = unsafe extern "C" fn(u64) -> i32;
type RsmiDevTempMetricGetFn = unsafe extern "C" fn(u32, u32, u32, *mut i64) -> i32;

unsafe {
    let lib = Library::new("librocm_smi64.so")?;
    let init: Symbol<RsmiInitFn> = lib.get(b"rsmi_init")?;
    init(0);
    // ... 采集数据 ...
}
```

### 架构

```rust
// 统一的 GPU 采集 trait
trait GpuCollector: Send {
    fn name(&self) -> &str;
    fn collect(&self) -> Result<GpuStats, GpuError>;
}

// 平台条件编译决定可用实现
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn create_gpu_collectors() -> Vec<Box<dyn GpuCollector>> {
    vec![
        NvidiaCollector::new(),   // 通过 libloading 尝试加载
        AmdCollector::new(),      // 通过 libloading 尝试加载
        IntelCollector::new(),    // 通过 sysfs 读取
    ]
}

#[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
fn create_gpu_collectors() -> Vec<Box<dyn GpuCollector>> {
    vec![]  // 非 Linux x86_64 无 GPU 支持
}
```

---

## 4. 构建与项目管理

| 工具 | 用途 | 替代 |
|------|------|------|
| **[cargo](https://doc.rust-lang.org/cargo/)** | 构建系统 | Makefile + CMake 双系统 |
| **[cargo-zigbuild](https://crates.io/crates/cargo-zigbuild)** | 静态链接 musl 的跨平台编译 | musl-gcc 静态编译 |
| **[bindgen](https://crates.io/crates/bindgen)** | C API 生成 Rust FFI 绑定 | 手写 extern "C" 声明 |
| **[cc](https://crates.io/crates/cc)** | 编译 C 代码 | 直接调用 gcc/clang |

### 静态编译示例

```bash
# 使用 zigbuild 生成静态链接的 musl 二进制
cargo zigbuild --release --target x86_64-unknown-linux-musl

# 等同于原项目的
# make STATIC=true
```

### Cargo.toml 结构示意

```toml
[package]
name = "btop"
version = "2.0.0"
edition = "2024"

[dependencies]
ratatui = "0.29"
crossterm = "0.28"
tokio = { version = "1", features = ["full"] }
sysinfo = "0.33"
nvml-wrapper = "0.10"
serde = { version = "1", features = ["derive"] }
toml = "0.8"
clap = { version = "4", features = ["derive"] }
nix = { version = "0.29", features = ["signal", "process"] }
tracing = "0.1"
thiserror = "2"
anyhow = "1"
dirs = "6"
libloading = "0.8"
unicode-width = "0.2"
chrono = "0.4"

[target.'cfg(target_os = "linux")'.dependencies]
# Linux 特定依赖

[target.'cfg(target_os = "macos")'.dependencies]
# macOS 特定依赖 (CoreFoundation, IOKit FFI)
```

---

## 5. 配置与数据

| Crate | 用途 | 对应原项目 |
|-------|------|-----------|
| **[toml](https://crates.io/crates/toml)** + **[serde](https://crates.io/crates/serde)** | 配置文件解析/序列化 | `btop_config.cpp` TOML 解析 |
| **[dirs](https://crates.io/crates/dirs)** | XDG 目录（`~/.config/btop/`） | 环境变量判断 |
| **[include_dir](https://crates.io/crates/include_dir)** | 编译时嵌入默认主题文件 | `themes/` 目录 |

### 配置结构

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct Config {
    pub color_theme: String,
    pub theme_background: bool,
    pub truecolor: bool,
    pub update_ms: u64,
    pub proc_sorting: String,
    pub proc_tree: bool,
    pub show_gpu: bool,
    // ... 更多配置项
}

impl Config {
    pub fn load() -> Result<Self, ConfigError> {
        let path = dirs::config_dir()
            .unwrap()
            .join("btop")
            .join("btop.conf");
        let content = std::fs::read_to_string(&path)?;
        Ok(toml::from_str(&content)?)
    }
}
```

---

## 6. 并发模型

### 方案对比

| 方案 | 适用场景 | 复杂度 |
|------|----------|--------|
| **tokio**（推荐） | 异步运行时，管理采集线程和 UI 刷新 | 中 |
| `std::thread` + `crossbeam` | 传统多线程模型（更接近原项目） | 低 |

### 推荐方案：tokio

原项目用 `std::thread` + `atomic<bool>` 控制采集线程的启停：

```rust
// tokio 版本 - 更优雅的定时采集
use tokio::time::{interval, Duration};
use std::sync::Arc;
use tokio::sync::RwLock;

async fn collection_loop(stats: Arc<RwLock<SystemStats>>, running: Arc<AtomicBool>) {
    let mut ticker = interval(Duration::from_millis(2000));
    let collector = LinuxCollector::new(); // 或其他平台

    while running.load(Ordering::Relaxed) {
        ticker.tick().await;
        let new_stats = collector.collect_all().await;
        *stats.write().await = new_stats;
    }
}

#[tokio::main]
async fn main() {
    let stats = Arc::new(RwLock::new(SystemStats::default()));
    let running = Arc::new(AtomicBool::new(true));

    // 并行的采集和 UI 渲染
    tokio::select! {
        _ = collection_loop(stats.clone(), running.clone()) => {},
        _ = ui_render_loop(stats.clone(), running.clone()) => {},
    }
}
```

### 对比原项目

```cpp
// 原项目 C++ 版本
std::atomic<bool> running{true};
std::thread collector([&] {
    while (running.load(std::memory_order_relaxed)) {
        collect_all();
        std::this_thread::sleep_for(std::chrono::milliseconds(2000));
    }
});
```

---

## 7. 错误处理与日志

| Crate | 用途 | 对应原项目 |
|-------|------|-----------|
| **[thiserror](https://crates.io/crates/thiserror)** | 自定义错误类型（库级别） | 返回值 + 错误码 |
| **[anyhow](https://crates.io/crates/anyhow)** | 应用级便捷错误处理 | - |
| **[tracing](https://crates.io/crates/tracing)** | 结构化日志 | `Logger` 类 |
| **[tracing-subscriber](https://crates.io/crates/tracing-subscriber)** | 日志输出到文件/终端 | 手工日志输出 |

### 示例

```rust
use thiserror::Error;

#[derive(Error, Debug)]
pub enum BtopError {
    #[error("Failed to read /proc/stat")]
    ProcRead(#[from] std::io::Error),
    #[error("GPU library {0} not found")]
    GpuLibNotFound(String),
    #[error("Config parse error: {0}")]
    Config(#[from] toml::de::Error),
}

// 使用 tracing 替代原项目的 Logger
use tracing::{info, warn, error, debug};

info!("Starting btop v{}", env!("CARGO_PKG_VERSION"));
warn!("GPU monitoring disabled: nvidia-ml not found");
error!("Failed to read CPU temperature: {}", err);
debug!("Collected {} processes in {}ms", count, elapsed);
```

---

## 8. 其他工具 Crate

| Crate | 用途 | 对应原项目 |
|-------|------|-----------|
| **[clap](https://crates.io/crates/clap)** | CLI 参数解析（derive 宏） | `btop_cli.cpp` |
| **[signal-hook](https://crates.io/crates/signal-hook)** | 信号处理（SIGTERM, SIGINT, SIGWINCH） | `signal()` 处理 |
| **[humantime](https://crates.io/crates/humantime)** | 人类可读时间/大小格式化 | `btop_tools.cpp` 格式化函数 |
| **[chrono](https://crates.io/crates/chrono)** | 时间处理 | `clock_format` 功能 |
| **[colored](https://crates.io/crates/colored)** | 终端色彩（非 UI 部分） | ANSI 色彩宏 |
| **[once_cell](https://crates.io/crates/once_cell)** | 惰性初始化全局状态 | 全局 Logger 单例 |

---

## 9. 技术栈总览

```
┌─────────────────────────────────────────────────────────┐
│                        应用层                             │
│  clap (CLI 解析)  │  toml+serde (配置)  │  tracing (日志) │
├─────────────────────────────────────────────────────────┤
│                        UI 层                             │
│            ratatui (声明式 TUI 组件框架)                    │
│  Layout │ Block │ Gauge │ Paragraph │ List │ Table      │
│                   crossterm (终端后端)                      │
│  24-bit 真彩色 │ 256 色降级 │ 鼠标事件 │ 同步输出           │
├─────────────────────────────────────────────────────────┤
│                      数据采集层                            │
│  sysinfo (通用指标)  │  /proc /sys (精细控制)  │  nix (系统调用) │
│  nvml-wrapper (NVIDIA)  │  FFI bindings (AMD)  │  sysfs (Intel) │
├─────────────────────────────────────────────────────────┤
│                      平台抽象层                            │
│  #[cfg(target_os = "linux")]     → mod linux;            │
│  #[cfg(target_os = "macos")]     → mod macos;            │
│  #[cfg(target_os = "freebsd")]   → mod freebsd;          │
│  #[cfg(target_os = "netbsd")]    → mod netbsd;           │
│  #[cfg(target_os = "openbsd")]   → mod openbsd;          │
├─────────────────────────────────────────────────────────┤
│                    并发层 (tokio)                          │
│  spawn │ select! │ interval │ RwLock │ AtomicBool       │
├─────────────────────────────────────────────────────────┤
│                    构建层 (cargo)                          │
│  cargo zigbuild (静态 musl) │ bindgen (C FFI) │ cc (C 编译) │
└─────────────────────────────────────────────────────────┘
```

---

## 10. 与原项目对比

| 维度 | 原项目 (C++) | Rust 重写 |
|------|-------------|-----------|
| **TUI 渲染** | 手工 ANSI 转义序列 (~3000 行) | ratatui 声明式组件 (~500 行) |
| **构建系统** | Makefile + CMake（双系统） | Cargo（单一） |
| **依赖管理** | 手工管理头文件（include/fmt） | Cargo.toml 声明式 |
| **内存安全** | 手动管理，存在泄漏/越界风险 | 编译期保证（所有权+借用检查） |
| **平台抽象** | `#ifdef` + 目录隔离 | `#[cfg]` 条件编译 + mod 隔离 |
| **错误处理** | 返回值 + 全局 Logger | `Result<T, E>` + `?` 操作符 + tracing |
| **并发安全** | 手工 atomic + mutex，易出错 | `Send`/`Sync` trait 编译期检查 |
| **跨平台编译** | 各平台分别配置工具链 | `cargo-zigbuild` 一键静态编译 |
| **打包分发** | snap/homebrew/源码包 | 单二进制 + `cargo-zigbuild` musl 静态编译 |
| **代码规模** | ~15,000 行 | 预计 ~10,000 行 |
| **测试** | CTest（CMake） | `cargo test` + 内置基准测试 |
| **文档** | README + 代码注释 | `cargo doc` 自动生成 API 文档 |

### 代码量预估

| 模块 | C++ 原行数 | Rust 预估行数 | 缩减原因 |
|------|-----------|--------------|----------|
| `btop_draw.cpp`（UI 渲染） | ~3000 | ~500 | ratatui 声明式组件替代手工 ANSI |
| `btop_config.cpp`（配置） | ~800 | ~300 | serde derive 宏自动序列化 |
| `btop_input.cpp`（输入） | ~600 | ~200 | crossterm 事件系统 |
| `btop_tools.cpp`（工具） | ~1500 | ~800 | 生态 crate 覆盖大部分需求 |
| `btop_collect.cpp`（采集）×5 平台 | ~4000 | ~3500 | 仍需平台特定代码 |
| 其他模块 | ~5200 | ~4700 | 类似规模 |

---

## 开发路线图建议

### Phase 1: 核心框架
- [ ] 搭建 Cargo 项目结构，配置 `Cargo.toml`
- [ ] 实现 ratatui + crossterm 主循环（事件循环、渲染循环）
- [ ] 实现配置系统（toml + serde）
- [ ] 实现 CLI 参数解析（clap）

### Phase 2: Linux 平台
- [ ] 实现 Linux 系统采集（sysinfo + /proc + /sys）
- [ ] 实现进程列表组件
- [ ] 实现 CPU/Memory/Network/Disk Box 组件
- [ ] 实现 GPU 监控（NVML + ROCm + Intel）

### Phase 3: 菜单与交互
- [ ] 实现主菜单/选项菜单/帮助菜单
- [ ] 实现键盘快捷键映射
- [ ] 实现鼠标交互
- [ ] 实现主题系统

### Phase 4: 跨平台
- [ ] macOS 平台适配（IOKit FFI）
- [ ] FreeBSD 平台适配（kvm + devstat）
- [ ] OpenBSD 平台适配
- [ ] NetBSD 平台适配

### Phase 5: 打磨
- [ ] 打包脚本（cargo-zigbuild 静态编译）
- [ ] CI/CD（GitHub Actions）
- [ ] 测试覆盖率
- [ ] 性能优化（flamegraph 分析）
