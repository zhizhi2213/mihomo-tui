#!/usr/bin/env bash
set -e

echo "🦀 正在编译并安装 Mihomo TUI..."

# 1. 检查 Rust / Cargo 环境
if ! command -v cargo &> /dev/null; then
    echo "❌ 未检测到 Cargo / Rust 工具链！"
    echo "💡 请先执行以下命令安装 Rust:"
    echo "   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    exit 1
fi

REPO_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
INSTALL_DIR="$HOME/.local/bin"

mkdir -p "$INSTALL_DIR" "$HOME/.config/mihomo"

# 2. 编译 Release 二进制
cargo build --release --manifest-path "$REPO_DIR/Cargo.toml"

# 3. 安装二进制到 ~/.local/bin
cp -f "$REPO_DIR/target/release/mihomo-tui" "$INSTALL_DIR/mihomo-tui"
chmod +x "$INSTALL_DIR/mihomo-tui"

echo "✅ 二进制程序已成功安装至: $INSTALL_DIR/mihomo-tui"

# 4. 配置环境变量与快捷别名 (~/.zshrc 或 ~/.bashrc)
SHELL_RC="$HOME/.zshrc"
[ ! -f "$SHELL_RC" ] && SHELL_RC="$HOME/.bashrc"

if [ -f "$SHELL_RC" ]; then
    # 确保 ~/.local/bin 在 PATH 中
    if [[ ":$PATH:" != *":$HOME/.local/bin:"* ]] && ! grep -q 'PATH=.*\.local/bin' "$SHELL_RC"; then
        echo "" >> "$SHELL_RC"
        echo '# Local Bin Directory' >> "$SHELL_RC"
        echo 'export PATH="$HOME/.local/bin:$PATH"' >> "$SHELL_RC"
    fi

    # 配置 alias mm
    if ! grep -q 'alias mm="mihomo-tui"' "$SHELL_RC"; then
        # 清理可能存在的旧别名
        sed -i '' '/alias mm=/d' "$SHELL_RC" 2>/dev/null || true
        echo "" >> "$SHELL_RC"
        echo '# Mihomo TUI 控制台快捷别名' >> "$SHELL_RC"
        echo 'alias mm="mihomo-tui"' >> "$SHELL_RC"
        echo "✅ 快捷别名 'mm' 已配置到 $SHELL_RC"
    fi
fi

echo ""
echo "🎉 安装完成！"
echo "👉 请运行 'source $SHELL_RC' 或重启终端。"
echo "👉 然后在终端输入 'mm' 即可立即使用！"
