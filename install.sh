#!/usr/bin/env bash
set -e

echo "🦀 正在编译并安装 Mihomo TUI (Pure Rust)..."

REPO_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
INSTALL_DIR="$HOME/.local/bin"
SCRIPTS_DIR="$HOME/Scripts"

mkdir -p "$INSTALL_DIR" "$SCRIPTS_DIR"

# 1. 编译 Release 二进制
cargo build --release --manifest-path "$REPO_DIR/Cargo.toml"

# 2. 安装二进制到 PATH 目录
cp -f "$REPO_DIR/target/release/mihomo-tui" "$INSTALL_DIR/mihomo-tui"
cp -f "$REPO_DIR/target/release/mihomo-tui" "$SCRIPTS_DIR/mihomo-tui"
chmod +x "$INSTALL_DIR/mihomo-tui" "$SCRIPTS_DIR/mihomo-tui"

echo "✅ 二进制程序已安装至: $INSTALL_DIR/mihomo-tui 与 $SCRIPTS_DIR/mihomo-tui"

# 3. 别名检查与配置
SHELL_RC="$HOME/.zshrc"
[ ! -f "$SHELL_RC" ] && SHELL_RC="$HOME/.bashrc"

if [ -f "$SHELL_RC" ]; then
    if ! grep -q 'alias mm="mihomo-tui"' "$SHELL_RC"; then
        # 移除旧别名如果存在
        sed -i '' '/alias mm=/d' "$SHELL_RC" 2>/dev/null || true
        echo "" >> "$SHELL_RC"
        echo "# Mihomo 终端控制台快捷别名" >> "$SHELL_RC"
        echo 'alias mm="mihomo-tui"' >> "$SHELL_RC"
        echo "✅ 别名 'mm' 已更新并指向 mihomo-tui 二进制"
    fi
fi

echo ""
echo "🎉 安装完成！"
echo "输入 'mm' 即可直接启动 Mihomo 全功能终端 Dashboard / CLI 工具！"
