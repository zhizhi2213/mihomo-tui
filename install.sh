#!/usr/bin/env bash
set -e

echo "🚀 正在安装 Mihomo TUI Dashboard & CLI..."

INSTALL_DIR="$HOME/.local/bin"
SCRIPTS_DIR="$HOME/Scripts"
REPO_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

mkdir -p "$INSTALL_DIR" "$SCRIPTS_DIR"

# 1. 拷贝 / 软链执行程序
chmod +x "$REPO_DIR/bin/mihomo-tui" "$REPO_DIR/bin/mihomo-cli" "$REPO_DIR/scripts/toggle-mihomo.sh"

ln -sf "$REPO_DIR/bin/mihomo-tui" "$INSTALL_DIR/mihomo-tui"
ln -sf "$REPO_DIR/bin/mihomo-cli" "$INSTALL_DIR/mihomo-cli"
ln -sf "$REPO_DIR/scripts/toggle-mihomo.sh" "$SCRIPTS_DIR/toggle-mihomo.sh"

echo "✅ 执行程序已安装至: $INSTALL_DIR/mihomo-tui, $INSTALL_DIR/mihomo-cli"
echo "✅ Raycast 脚本已安装至: $SCRIPTS_DIR/toggle-mihomo.sh"

# 2. 配置环境变量与别名 (检测 ~/.zshrc 或 ~/.bashrc)
SHELL_RC="$HOME/.zshrc"
[ ! -f "$SHELL_RC" ] && SHELL_RC="$HOME/.bashrc"

if [ -f "$SHELL_RC" ]; then
    if ! grep -q "alias mm=" "$SHELL_RC"; then
        echo "" >> "$SHELL_RC"
        echo "# Mihomo TUI & CLI 别名" >> "$SHELL_RC"
        echo 'alias mm="toggle-mihomo.sh"' >> "$SHELL_RC"
        echo "✅ 别名 'mm' 已添加到 $SHELL_RC"
    else
        echo "ℹ️  别名 'mm' 已存在于 $SHELL_RC"
    fi
fi

echo ""
echo "🎉 安装完成！请在终端运行 'source $SHELL_RC' 或重启终端。"
echo "输入 'mm' 即可立即启动 Mihomo 终端全屏 Dashboard！"
