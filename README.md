<div align="center">

# ⚡ Mihomo TUI

### 极速、现代、优雅的 Mihomo (Clash.Meta) 终端全屏 Dashboard & 控制台 (Lazygit 风格)

[![GitHub Repo](https://img.shields.io/badge/GitHub-mihomo--tui-blue?style=for-the-badge&logo=github)](https://github.com/zhizhi2213/mihomo-tui)
![Rust](https://img.shields.io/badge/Rust-1.75+-orange?style=for-the-badge&logo=rust)
![Ratatui](https://img.shields.io/badge/Ratatui-0.29-red?style=for-the-badge)
![License](https://img.shields.io/badge/License-MIT-green?style=for-the-badge)

**基于 [Ratatui](https://github.com/ratatui/ratatui) 与 Rust 构建的 Mihomo 现代化终端全屏控制台。**  
*Lazygit 联动多面板布局 · 焦点高亮系统 · 毫秒级原生渲染 · 实时动态波形图 · 单一独立二进制 · 零脚本依赖 · 内存占用仅 ~2MB*

</div>

---

## ✨ 核心特性

- 🎨 **Lazygit 风格多面板设计**：左侧面板（状态/流量、策略组、快捷设置）与右侧主视图（节点测速、活跃连接、分流规则、实时日志）实时无缝联动。
- 🎯 **清晰明确的焦点系统**：当前活动面板使用**高亮绿色圆角边框** `[ 2 📁 策略组 (Groups) ]` 突出显示，支持 `1~7`、`Tab`、`h/l` 快速切换。
- 🛡️ **原生深度 TUN 模式**：内置 macOS `utun` 虚拟网卡支持，支持在控制台中按 `T` 键毫秒级即时热切换。
- 📁 **本地配置热重载与导入**：按 `c` 弹出本地 YAML 列表热重载，按 `a` 输入外部 YAML 路径自动导入并即时生效。
- ⚡ **未启动一键引导**：未启动核心时输入 `mm`，展示居中启动引导弹窗，按 `Enter` 或 `s` 立即在后台静默拉起核心并无缝进入监控。
- 📊 **动态流量波形图**：高精度上下行速率计算与平滑波形图展示。
- 📖 **Lazygit 风格快捷键速查**：随时按 **`?`** 呼出全屏快捷键浮窗帮助。

---

## 🚀 快速安装

适用于 **macOS (Apple Silicon M1~M4 / Intel)**：

```bash
# 1. 克隆仓库
git clone https://github.com/zhizhi2213/mihomo-tui.git
cd mihomo-tui

# 2. 一键编译并安装
bash install.sh
```

> **提示**：安装脚本会自动检测并配置 `alias mm="mihomo-tui"` 与环境变量。如果没有 Mihomo 核心，脚本会自动通过 Homebrew 或官方 Release 下载安装。

---

## ⌨️ 快捷键速查 (Lazygit Style)

| 快捷键 | 功能描述 |
| :--- | :--- |
| **`1` ~ `3`** | 直接聚焦左侧面板（`1`: 状态流量, `2`: 策略组, `3`: 快捷设置） |
| **`4` ~ `7`** | 直接切换右侧主视图（`4`: 节点列表, `5`: 活跃连接, `6`: 分流规则, `7`: 实时日志） |
| **`Tab` / `h` / `l`** | 在左侧面板栏与右侧主视图之间快速切换焦点 |
| **`j` / `k`** 或 **`↑` / `↓`** | 在当前活动面板中上下移动光标 |
| **`Space`** 或 **`Enter`** | **确认切换节点** / 执行当前选中设置项 (类似 Lazygit) |
| **`t`** | 对当前选中的策略组发起批量健康延迟测速 (Ping) |
| **`T`** (大写) | 全局一键即时开启 / 关闭 TUN 虚拟网卡模式 |
| **`c`** | 打开本地 YAML 配置文件列表选择器 (回车热重载) |
| **`a`** | 导入新的外部 YAML 配置文件并热重载生效 |
| **`d`** | 切断选中的单条网络连接 (在连接视图) |
| **`C`** (大写) | 一键清空断开所有活跃网络连接 |
| **`r`** | 一键同步配置并重启 Mihomo 核心 |
| **`s`** | 核心未运行时一键启动核心 |
| **`?`** | 打开 / 关闭 Lazygit 风格快捷键帮助浮窗 |
| **`q`** / **`ESC`** | 退出控制台 / 关闭当前弹窗 |

---

## 🛠️ CLI 命令行模式

除全屏 TUI 模式外，还支持直接在终端执行原生子命令：

```bash
# 启动 TUI 控制台 (无参数)
mm

# 启动 / 停止 / 重启核心
mm start [-c /path/to/config.yaml]
mm stop
mm restart

# 查看系统状态详情
mm status

# 测速所有节点
mm test

# 切换 TUN 模式
mm tun [on|off]

# 切换 macOS 系统代理
mm sys [on|off]

# 切换分流模式
mm rule      # 规则分流
mm global    # 全局代理
mm direct    # 全局直连

# 导入外部 YAML 配置文件
mm import ~/Downloads/my_config.yaml

# 快速清空所有活跃连接
mm flush
```

---

## 📄 开源许可证

本项目基于 [MIT License](LICENSE) 开源。
