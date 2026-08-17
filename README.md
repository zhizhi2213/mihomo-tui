# ⚡ Mihomo TUI Dashboard (Rust Edition)

<div align="center">

![Mihomo TUI](https://img.shields.io/badge/Mihomo-TUI%20Dashboard-00ADB5?style=for-the-badge&logo=terminal)
![Rust](https://img.shields.io/badge/Rust-1.75+-DEA584?style=for-the-badge&logo=rust&logoColor=white)
![Ratatui](https://img.shields.io/badge/Ratatui-0.29-blue?style=for-the-badge)
![Platform](https://img.shields.io/badge/Platform-macOS%20%7C%20Linux-black?style=for-the-badge&logo=apple)
![License](https://img.shields.io/badge/License-MIT-green?style=for-the-badge)

**基于 [Ratatui](https://github.com/ratatui/ratatui) 与 Rust 构建的 Mihomo (Clash.Meta) 现代化终端全屏 Dashboard & CLI 工具。**  
*极高颜值 · 毫秒级原生渲染 · 仿 MetaCubeXD 布局 · 实时流量图表 · 单一独立二进制 · 零脚本依赖 · 内存占用仅 ~2MB*

</div>

---

## 🌟 核心亮点

- 🦀 **Rust 原生性能**：采用 Rust + Tokio 异步运行时与 Ratatui 现代化终端 UI 引擎，启动时间 < 5ms，常驻内存仅 ~2MB。
- 📈 **实时动态流量走势图 (Sparklines)**：双通道动态绘制实时上传/下载速率走势图。
- 🚀 **策略组与节点双栏管理**：左侧策略组导航，右侧节点列表实时展示当前选中节点 (`✓`) 与测速延迟毫秒数色块，按 `Enter` 即时无感切换节点。
- ⚡ **即时批量测速 (Health Check)**：按 `t` 键异步触发节点延迟测速，毫秒级刷新延迟。
- 🔗 **活跃连接管理**：实时监控全网络连接走向与进程名，按 `d` 精准切断连接，按 `C` 一键切断清空全部连接。
- 🛡️ **热配置即时切换**：无需重启核心，按 `T` 键即时开关 TUN 模式，支持规则/全局/直连模式一键切换。
- 📦 **单文件静态分发**：编译产物为独立的单一二进制，无任何运行时依赖。

---

## 📸 界面预览

### 1. 📊 全屏概览看板 (`Overview`)
```text
 ⚡ MIHOMO METACUBEXD 终端控制台                          [🟢 核心运行中] 
 1. 概览 (Overview)   2. 策略与节点 (Proxies)   3. 连接管理 (Conns)   4. 规则列表 (Rules)  ...
──────────────────────────────────────────────────────────────────────────────────────────
┌── ⬆ 上传速率 (12.4 KB/s) ──────┐ ┌── ⬇ 下载速率 (1.2 MB/s) ───────┐
│     ▄▆█                        │ │  ▂▅██▇▆▅▄▃▂                    │
└────────────────────────────────┘ └────────────────────────────────┘
┌── 📊 资源统计与连接 ────────────┐ ┌── 🛡️ 路由模式与网络端口 ───────┐
• 物理内存占用:  5.9 MB           │ • 分流路由模式:  RULE (规则分流)   │
• 活跃网络连接:  42 个            │ • TUN 虚拟网卡:  🟢 开启 (utun8)   │
• 累计上传流量:  289.0 MB         │ • 端口监听设置:  Mixed: 7893       │
• 累计下载流量:  1.6 GB           │ • Web 面板地址:  https://metacub...│
└────────────────────────────────┘ └────────────────────────────────┘
```

### 2. 🚀 策略组与节点管理 (`Proxies`)
```text
📁 策略组列表                      🚀 [🚀 手动切换] 节点列表 (当前: SG1-HY2) [Enter切换/t测速]
 🚀 手动切换 (SG1-HY2)             ✓ SG1-HY2                     [  82 ms]
 🌏 全局加速 (自动选择)              HK-3                        [  45 ms]
 🤖 OpenAi   (狮城节点)              JP7-HY2                     [ 110 ms]
 📺 哔哩哔哩 (DIRECT)                US-1TCP                     [ 210 ms]
```

---

## 📦 快速安装与编译

### 1. 克隆代码库
```bash
git clone https://github.com/zhizhi2213/mihomo-tui.git ~/mihomo-tui
cd ~/mihomo-tui
```

### 2. 一键编译与安装
```bash
bash install.sh
source ~/.zshrc  # 或 source ~/.bashrc
```

---

## 🎮 快捷键指南

| 快捷键 | 功能说明 |
| :--- | :--- |
| `Tab` 或 `1`~`6` | 快速在 6 大功能 Tab 标签页间切换 |
| `c` (小写) | **📁 一键呼出 YAML 配置文件选择弹窗 (支持热重载切换)** |
| `↑` / `↓` (或 `j`/`k`) | 上下移动光标浏览列表 |
| `←` / `→` (或 `h`/`l`) | 切换策略组 / 栏目 |
| `Enter` | 确认选择（切换节点 / 切换配置 / 执行控制设置） |
| `t` | 对当前策略组触发即时延迟测速 (Health Check) |
| `T` (大写) | 一键开启 / 关闭 TUN 虚拟网卡模式 |
| `r` | 一键同步配置并重启核心 |
| `d` | 切断选中的网络连接 |
| `C` (大写) | 一键清空所有活跃网络连接 |
| `q` 或 `ESC` | 退出终端 Dashboard / 关闭弹窗 |

---

## ⚡ 命令行直接调用 (CLI)

除了全屏 TUI 模式，编译出的二进制也支持直接传参运行：

```bash
# 启动全屏 TUI Dashboard
mm
# 或 mihomo-tui

# 核心启停与指定配置
mm start                          # 启动核心 (加载默认配置)
mm start -c ~/Downloads/node.yaml # 启动核心并加载指定自定义 YAML 配置
mm stop                           # 停止核心
mm restart                        # 重启核心
mm restart -c ~/Downloads/node.yaml # 重启核心并加载指定配置

# 配置文件管理与导入
mm config                         # 交互式选择 ~/.config/mihomo 下的本地配置并热重载
mm config /path/to/custom.yaml   # 直接指定并热重载某个外部 YAML 配置文件
mm import /path/to/new.yaml      # 导入外部 YAML 配置文件至 ~/.config/mihomo 并立即热重载生效
mm add /path/to/new.yaml         # mm import 的别名指令

# 节点与网络控制
mm test          # 批量节点测速
mm tun [on|off]  # 开启/关闭 TUN 模式
mm sys [on|off]  # 开启/关闭 系统代理
mm rule          # 切换为 规则分流 模式
mm global        # 切换为 全局代理 模式
mm direct        # 切换为 全局直连 模式
mm flush         # 清空所有活跃连接
mm status        # 打印系统详细状态看板
mm web           # 浏览器打开 Web 控制面板
```

---

## 📄 开源许可证

本项目基于 [MIT License](LICENSE) 开源。
