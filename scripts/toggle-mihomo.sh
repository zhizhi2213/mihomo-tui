#!/bin/bash

# Required parameters:
# @raycast.schemaVersion 1
# @raycast.title Mihomo 代理管理
# @raycast.mode compact

# Optional parameters:
# @raycast.icon 🌐
# @raycast.argument1 { "type": "dropdown", "placeholder": "选择操作", "data": [{"title": "终端控制台 Dashboard (TUI)", "value": "tui"}, {"title": "弹出选择菜单 (Menu)", "value": "menu"}, {"title": "启动核心 (Start)", "value": "start"}, {"title": "停止核心 (Stop)", "value": "stop"}, {"title": "重启核心 (Restart)", "value": "restart"}, {"title": "选择节点 (Nodes)", "value": "node"}, {"title": "一键测速 (SpeedTest)", "value": "test"}, {"title": "开启 TUN 模式", "value": "tun on"}, {"title": "关闭 TUN 模式", "value": "tun off"}, {"title": "开启系统代理", "value": "sys"}, {"title": "切换为规则模式 (Rule)", "value": "rule"}, {"title": "切换为全局模式 (Global)", "value": "global"}, {"title": "切换为直连模式 (Direct)", "value": "direct"}, {"title": "清理全部连接 (Flush)", "value": "flush"}, {"title": "查看状态 & 打开面板", "value": "web"}] }

# Documentation:
# @raycast.description 全功能终端交互管理 Mihomo (Clash.Meta) 策略组节点、测速、TUN与连接
# @raycast.author Zhao

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BIN_DIR="$(dirname "$SCRIPT_DIR")/bin"

# Fallback to globally installed paths if not in source tree
if [ -f "$BIN_DIR/mihomo-tui" ]; then
    TUI_BIN="$BIN_DIR/mihomo-tui"
    CLI_BIN="$BIN_DIR/mihomo-cli"
elif [ -f "$HOME/Scripts/mihomo-tui.py" ]; then
    TUI_BIN="$HOME/Scripts/mihomo-tui.py"
    CLI_BIN="$HOME/Scripts/mihomo-cli.py"
else
    TUI_BIN="mihomo-tui"
    CLI_BIN="mihomo-cli"
fi

if [ $# -eq 0 ] && [ -t 0 ]; then
    exec "$TUI_BIN"
elif [ "$1" = "tui" ] || [ "$1" = "ui" ] || [ "$1" = "dashboard" ]; then
    exec "$TUI_BIN"
else
    exec "$CLI_BIN" "$@"
fi
