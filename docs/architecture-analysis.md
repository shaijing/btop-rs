# btop 架构与技术栈分析

## 项目概览

btop 是一个用 **C++23** 编写的跨平台系统资源监视器，由 [aristocratos](https://github.com/aristocratos/btop) 开发，是 bashtop/bpytop 的 C++ 继任者。

- **许可证**: Apache License 2.0
- **代码规模**: ~1.5 万行 C++
- **平台**: Linux / macOS / FreeBSD / NetBSD / OpenBSD

---

## 语言与标准

| 类别 | 技术 |
|------|------|
| 主语言 | C++23（`CMAKE_CXX_STANDARD 23`） |
| 构建脚本 | GNU Make, Shell |
| CI 配置 | YAML（GitHub Actions） |

### C++23 新特性使用

- `std::optional::and_then`
- `std::expected`
- `std::ranges`
- `std::ranges::to`
- `std::string::contains`

---

## 构建系统

### 双构建系统

| 构建方式 | 状态 | 最小版本 |
|----------|------|----------|
| **GNU Make** | 主要/官方（Makefile v1.6） | - |
| **CMake + Ninja** | 社区维护备选 | CMake ≥ 3.25 |

### 编译器要求

| 编译器 | 最低版本 |
|--------|----------|
| GCC | 14+ |
| Clang | 19+ |

### 编译选项

```cmake
# C++ 标准
CMAKE_CXX_STANDARD 23

# 安全选项
-fstack-clash-protection   # 栈冲突保护
-fstack-protector           # 栈溢出保护
-fcf-protection             # 控制流完整性

# 优化
-flto                       # 链接时优化（Release 默认 ON）
-O2                         # 优化级别

# 调试硬化
-D_GLIBCXX_ASSERTIONS
-D_LIBCPP_HARDENING_MODE=_LIBCPP_HARDENING_MODE_DEBUG
```

---

## 外部依赖 — 极简设计

btop 的核心设计原则是 **零外部运行时依赖**，所有系统信息直接从内核接口读取。

### 内置头文件库（无需链接）

| 库 | 位置 | 用途 | 来源 |
|----|------|------|------|
| **fmt** | `include/fmt/` | 字符串格式化 | MIT Licensed |
| **widechar_width** | `include/widechar_width.hpp` | Unicode 17 字符宽度计算 | [ridiculousfish/widecharwidth](https://github.com/ridiculousfish/widecharwidth/) |

### 系统库（平台相关）

| 库 | 平台 | 用途 |
|----|------|------|
| **pthread** | 全部 | POSIX 多线程 |
| **libdl** | Linux（非静态） | 动态库加载 |
| **kvm** | FreeBSD/OpenBSD/NetBSD | 内核数据访问 |
| **devstat** | FreeBSD | 设备统计 |
| **libelf** | FreeBSD（静态构建） | ELF 文件解析 |
| **proplib** | NetBSD | 属性容器 |
| **CoreFoundation** | macOS | 系统框架 |
| **IOKit** | macOS | 设备访问 |
| **IOReport** | macOS ARM64（可选） | GPU 性能数据 |

### GPU 监控（Linux only，运行时动态加载）

| GPU 厂商 | 依赖 | 加载方式 |
|----------|------|----------|
| **NVIDIA** | nvidia-ml（NVML） | `dlopen` 运行时动态加载 |
| **AMD** | rocm_smi_lib | 可选静态链接（`RSMI_STATIC=true`） |
| **Intel** | sysfs 读取 | 纯文件读取，无库依赖 |

---

## 源码结构

```
btop/
├── src/                          # C++ 源码
│   ├── main.cpp                  # 入口点
│   ├── btop.cpp/.hpp             # 核心逻辑
│   ├── btop_cli.cpp/.hpp         # CLI 接口
│   ├── btop_config.cpp/.hpp      # 配置管理（TOML 解析）
│   ├── btop_draw.cpp/.hpp        # UI 渲染（~3000 行纯 ANSI 转义序列）
│   ├── btop_input.cpp/.hpp       # 输入处理（键盘/鼠标）
│   ├── btop_menu.cpp/.hpp        # 菜单系统
│   ├── btop_shared.cpp/.hpp      # 共享数据结构
│   ├── btop_theme.cpp/.hpp       # 主题管理
│   ├── btop_tools.cpp/.hpp       # 工具函数
│   ├── btop_log.cpp/.hpp         # 日志系统
│   ├── config.h.in               # CMake 配置模板
│   │
│   ├── linux/                    # Linux 平台实现
│   │   ├── btop_collect.cpp      # 指标采集（/proc, /sys, sysfs）
│   │   └── intel_gpu_top/        # Intel GPU 监控（来自 freedesktop.org IGT）
│   │
│   ├── osx/                      # macOS 平台实现
│   │   ├── btop_collect.cpp      # 指标采集（IOKit）
│   │   ├── sensors.cpp/.hpp      # 传感器接口
│   │   └── smc.cpp/.hpp          # SMC 系统管理控制器
│   │
│   ├── freebsd/                  # FreeBSD 平台实现
│   │   └── btop_collect.cpp      # 指标采集（sysctl, devstat, kvm）
│   │
│   ├── openbsd/                  # OpenBSD 平台实现
│   │   ├── btop_collect.cpp      # 指标采集（sysctl, kvm）
│   │   └── sysctlbyname.cpp/.h   # sysctlbyname 封装
│   │
│   └── netbsd/                   # NetBSD 平台实现
│       └── btop_collect.cpp      # 指标采集（sysctl, kvm, proplib）
│
├── include/                      # 内置头文件依赖
│   └── fmt/                      # {fmt} 格式化库（header-only）
│
├── cmake/                        # CMake Find 模块
│   ├── Findkvm.cmake
│   ├── Finddevstat.cmake
│   ├── Findelf.cmake
│   └── Findproplib.cmake
│
├── tests/                        # CTest 单元测试
├── themes/                       # 主题文件
├── snap/                         # Snapcraft 打包
├── Img/                          # 图标/截图资源
├── .github/workflows/            # CI/CD（13 个工作流）
├── Makefile                      # 主构建系统
├── CMakeLists.txt                # CMake 构建配置
└── README.md                     # 项目文档
```

---

## 平台抽象设计

btop 采用 **目录隔离 + 条件编译** 的平台抽象策略：

```cpp
// CMakeLists.txt 中的条件编译
if(APPLE)
    target_sources(libbtop PRIVATE src/osx/btop_collect.cpp src/osx/sensors.cpp src/osx/smc.cpp)
elseif(CMAKE_SYSTEM_NAME STREQUAL "FreeBSD")
    target_sources(libbtop PRIVATE src/freebsd/btop_collect.cpp)
elseif(CMAKE_SYSTEM_NAME STREQUAL "OpenBSD")
    target_sources(libbtop PRIVATE src/openbsd/btop_collect.cpp src/openbsd/sysctlbyname.cpp)
elseif(LINUX)
    target_sources(libbtop PRIVATE src/linux/btop_collect.cpp)
endif()
```

每个平台提供相同接口（`Collector::collect()`），但内部实现完全不同。

---

## 终端 UI 渲染

btop 的 UI 层是纯手工实现的，不使用任何 UI 框架：

- **渲染方式**: 直接输出 ANSI 转义序列到 stdout
- **色彩**: 24-bit 真彩色 + 256 色降级 + 16 色 TTY 模式
- **图形**: Unicode Braille Patterns（U+2800-U+28FF）、Block Elements、Box Drawing
- **鼠标**: 终端鼠标转义序列解析
- **同步输出**: 终端同步输出序列（减少闪烁）
- **刷新率**: 默认 2000ms 更新间隔

---

## 配置系统

- **格式**: TOML（`btop.conf`）
- **位置**: `$XDG_CONFIG_HOME/btop/` 或 `$HOME/.config/btop/`
- **主题**: 独立 `.theme` 文件，兼容 bashtop/bpytop 格式

---

## CI/CD

13 个 GitHub Actions 工作流覆盖：

- 全平台持续构建（Linux/macOS/FreeBSD/NetBSD/OpenBSD）
- CMake 构建验证
- GPU 构建（NVIDIA/AMD/Intel）
- Snap 打包
- 安全检查（zizmor）

---

## 关键设计决策

1. **零外部依赖**: 不依赖任何第三方 C++ 库（fmt 是唯一的例外，header-only 内置）
2. **动态 GPU 加载**: GPU 库通过 `dlopen` 运行时加载，编译时无需 GPU SDK
3. **双构建系统**: Makefile 是官方主力，CMake 由社区维护
4. **平台特定子目录**: 而非 `#ifdef` 大杂烩，每个平台有独立实现文件
5. **直接内核接口**: 不通过中间层库，直接从 `/proc`、`/sys`、`sysctl` 等接口读取
