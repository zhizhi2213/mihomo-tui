# ⚡ Mihomo TUI Dashboard & CLI

<div align="center">

![Mihomo TUI](https://img.shields.io/badge/Mihomo-TUI%20Dashboard-00ADB5?style=for-the-badge&logo=terminal)
![Python 3](https://img.shields.io/badge/Python-3.8+-3776AB?style=for-the-badge&logo=python&logoColor=white)
![Platform](https://img.shields.io/badge/Platform-macOS%20%7C%20Linux-black?style=for-the-badge&logo=apple)
![License](https://img.shields.io/badge/License-MIT-green?style=for-the-badge)

**专为 [Mihomo (Clash.Meta)](https://github.com/MetaCubeX/mihomo) 打造的全功能终端交互式 Dashboard & CLI 工具。**  
*零外部 Python 依赖 · 原生全屏 TUI · 仿 MetaCubeXD 布局 · 毫秒级极速响应 · 支持 fzf 搜索与 Raycast 联动*

</div>

---

## 🌟 核心特性

- 🖥 **原生全屏 TUI Dashboard**：基于 Python 内置 `curses` 实现，风格与布局深度参考 [MetaCubeXD](https://github.com/MetaCubeX/metacubexd) 与 `lazygit`。
- 🚀 **策略组与节点管理**：双栏分屏浏览策略组与节点，实时高亮当前选中节点与测速延迟，一键回车无感切换。
- ⚡ **即时批量测速 (Health Check)**：支持对当前策略组或全局节点一键测速并动态刷新延迟色块。
- 🔗 **实时连接管理**：动态追踪全部联网请求（域名、进程名、分流规则、上下行流量），支持精准切断连接或一键清空全部连接。
- 🛡️ **热切换支持**：无需重启核心即可即时开关 TUN 模式、切换 macOS 系统代理、切换分流模式 (Rule / Global / Direct)。
- 📊 **系统监控看板**：毫秒级展示物理内存占用 (RSS)、活跃连接数、累计上传/下载流量与核心版本。
- ⚡ **零第三方依赖**：纯 Python 标准库编写，无需 `pip install` 任何额外依赖包。
- 🔍 **支持 fzf 交互与快捷脚本**：支持作为独立 TUI 运行，也支持通过 `fzf` 弹出快速菜单或通过命令行参数脚本化调用。

---

## 📸 界面预览

### 1. 全屏 TUI Dashboard 概览 (`mm` / `mm tui`)
```text
  ⚡ MIHOMO METACUBEXD 终端控制台                  [🟢 核心运行中] 
 1. 概览 (Overview)   2. 策略与节点 (Proxies)   3. 连接管理 (Conns)   4. 规则列表 (Rules)  ...
──────────────────────────────────────────────────────────────────────────────────────
┌── 📊 实时流量与系统资源 ──────────────────────────────────────┐
• 物理内存占用:  17.4 MB
• 活跃连接数:    42 个连接
• 累计上传流量:  250.3 MB
• 累计下载流量:  1.6 GB
└───────────────────────────────────────────────────────────────┘
┌── 🛡️ 路由模式与网络端口 ──────────────────────────────────────┐
• 分流模式:      RULE (规则分流)
• TUN 虚拟网卡:  🟢 开启 (utun8 | System)
• 代理端口:      Mixed: 7893 | HTTP: 7890 | REST: http://127.0.0.1:9090
• Web 面板地址:  https://metacubex.github.io/metacubexd/#/overview
└───────────────────────────────────────────────────────────────┘
```

### 2. 策略组与节点双栏管理 (`Tab 2`)
```text
📁 策略组列表                      🚀 [🚀 手动切换] 节点列表 (当前: SG1-HY2)
 🚀 手动切换 (SG1-HY2)             ✓ SG1-HY2                     [  82ms]
 🌏 全局加速 (自动选择)              HK-3                        [  45ms]
 🤖 OpenAi   (狮城节点)              JP7-HY2                     [ 110ms]
 📺 哔哩哔哩 (DIRECT)                US-1TCP                     [ 210ms]
 ♻️ 自动选择 (HK-3)
```

---

## 📦 快速安装

### 1. 克隆本仓库
```bash
git clone https://github.com/zhizhi2213/mihomo-tui.git ~/mihomo-tui
cd ~/mihomo-tui
```

### 2. 运行一键安装脚本
```bash
bash install.sh
source ~/.zshrc  # 或 source ~/.bashrc
```

---

## 🎮 使用指南

### 1. 启动全屏 TUI Dashboard (推荐)
直接在终端输入：
```bash
mm
```

#### ⌨️ TUI 快捷键一览
| 快捷键 | 功能说明 |
| :--- | :--- |
| `Tab` 或 `1`~`6` | 快速在 6 大功能 Tab 标签页间切换 |
| `↑` / `↓` (或 `j`/`k`) | 上下移动光标浏览列表 |
| `←` / `→` (或 `h`/`l`) | 切换策略组 / 栏目 |
| `Enter` | 确认选择（切换节点 / 执行控制项） |
| `t` | 对当前策略组触发即时延迟测速 |
| `T` (大写) | 一键开启 / 关闭 TUN 虚拟网卡模式 |
| `r` | 同步配置并重启核心 |
| `d` | 切断选中的网络连接 |
| `C` (大写) | 一键清空所有活跃网络连接 |
| `q` 或 `ESC` | 退出终端 Dashboard |

---

### 2. 命令行快速直达指令

除了全屏 TUI，还支持极速命令行传参直达：

```bash
# 核心生命周期
mm start         # 启动核心
mm stop          # 停止核心
mm restart       # 重启核心

# 功能控制 (无需重启)
mm node          # fzf 弹出式选择节点
mm test          # 节点一键批量测速
mm tun [on|off]  # 开启/关闭/切换 TUN 模式
mm sys [on|off]  # 开启/关闭 macOS 系统代理
mm rule          # 切换为 规则分流 模式
mm global        # 切换为 全局代理 模式
mm direct        # 切换为 全局直连 模式

# 监控与日志
mm top           # 类似 top 的实时上下行速率看板
mm conn          # 实时连接查看与切断
mm log           # 实时查看核心运行日志
mm status        # 打印系统详细状态参数看板
mm menu          # 弹出 fzf 交互式选择菜单
```

---

## ⚙️ 环境变量配置 (可选)

可根据个人环境在 `~/.zshrc` 或 `~/.bashrc` 中定制默认参数：

```bash
export MIHOMO_API="http://127.0.0.1:9090"                       # Mihomo RESTful API 地址
export MIHOMO_CONFIG="$HOME/.config/mihomo/clashVerge.yaml"      # 配置文件路径
export MIHOMO_BIN="/opt/homebrew/bin/mihomo"                    # Mihomo 执行文件路径
export MIHOMO_NET_SERVICE="Wi-Fi"                               # 系统代理的网络服务名称
```

---

## 📄 开源许可证

本项目基于 [MIT License](LICENSE) 开源。
