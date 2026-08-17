#!/usr/bin/env bash
set -e

echo "🦀 正在编译并安装 Mihomo TUI (Rust + Ratatui)..."

REPO_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
INSTALL_DIR="$HOME/.local/bin"
SCRIPTS_DIR="$HOME/Scripts"

mkdir -p "$INSTALL_DIR" "$SCRIPTS_DIR"

# 1. 编译 release 二进制
cargo build --release --manifest-path "$REPO_DIR/Cargo.toml"

# 2. 安装二进制与脚本
cp -f "$REPO_DIR/target/release/mihomo-tui" "$INSTALL_DIR/mihomo-tui"
cp -f "$REPO_DIR/target/release/mihomo-tui" "$SCRIPTS_DIR/mihomo-tui"
chmod +x "$INSTALL_DIR/mihomo-tui" "$SCRIPTS_DIR/mihomo-tui"

# 更新 toggle-mihomo.sh 封装入口
cat << 'EOF' > "$SCRIPTS_DIR/toggle-mihomo.sh"
#!/bin/bash

# Required parameters:
# @raycast.schemaVersion 1
# @raycast.title Mihomo 代理管理
# @raycast.mode compact

# Optional parameters:
# @raycast.icon 🌐
# @raycast.argument1 { "type": "dropdown", "placeholder": "选择操作", "data": [{"title": "终端全屏 Dashboard (Rust)", "value": "tui"}, {"title": "启动核心 (Start)", "value": "start"}, {"title": "停止核心 (Stop)", "value": "stop"}, {"title": "重启核心 (Restart)", "value": "restart"}, {"title": "节点一键测速 (SpeedTest)", "value": "test"}, {"title": "开启/关闭 TUN 模式", "value": "tun"}, {"title": "开启/关闭 系统代理", "value": "sys"}, {"title": "规则分流模式 (Rule)", "value": "rule"}, {"title": "全局代理模式 (Global)", "value": "global"}, {"title": "全局直连模式 (Direct)", "value": "direct"}, {"title": "清理活跃连接 (Flush)", "value": "flush"}, {"title": "查看系统状态", "value": "status"}, {"title": "打开 Web 控制面板", "value": "web"}] }

# Documentation:
# @raycast.description 基于 Rust + Ratatui 构建的高性能 Mihomo 终端控制台
# @raycast.author Zhao

if [ $# -eq 0 ] && [ -t 0 ]; then
    exec "$HOME/.local/bin/mihomo-tui"
else
    exec "$HOME/.local/bin/mihomo-tui" "$@"
fi
EOF
chmod +x "$SCRIPTS_DIR/toggle-mihomo.sh"

echo "✅ Rust 二进制已安装至: $INSTALL_DIR/mihomo-tui"
echo "✅ Raycast 脚本已更新至: $SCRIPTS_DIR/toggle-mihomo.sh"

# 3. 别名检查
SHELL_RC="$HOME/.zshrc"
[ ! -f "$SHELL_RC" ] && SHELL_RC="$HOME/.bashrc"

if [ -f "$SHELL_RC" ]; then
    if ! grep -q "alias mm=" "$SHELL_RC"; then
        echo "" >> "$SHELL_RC"
        echo "# Mihomo TUI & CLI (Rust 版) 快捷别名" >> "$SHELL_RC"
        echo 'alias mm="toggle-mihomo.sh"' >> "$SHELL_RC"
        echo "✅ 别名 'mm' 已添加到 $SHELL_RC"
    fi
fi

echo ""
echo "🎉 安装成功！在终端输入 'mm' 即可立即启动 Rust 版高颜值全屏 Dashboard！"
