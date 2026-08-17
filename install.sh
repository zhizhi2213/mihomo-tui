#!/usr/bin/env bash
set -e

echo "🦀 正在编译并安装 Mihomo TUI (Lazygit Style)..."

# 1. 检查 Rust / Cargo 环境
if ! command -v cargo &> /dev/null; then
    echo "❌ 未检测到 Cargo / Rust 工具链！"
    echo "💡 请先执行以下命令安装 Rust:"
    echo "   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    exit 1
fi

REPO_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
INSTALL_DIR="$HOME/.local/bin"
SCRIPTS_DIR="$HOME/Scripts"

mkdir -p "$INSTALL_DIR" "$SCRIPTS_DIR" "$HOME/.config/mihomo"

# 2. 检查并自动安装 Mihomo (Clash.Meta) 核心
if ! command -v mihomo &> /dev/null && [ ! -f "/opt/homebrew/bin/mihomo" ] && [ ! -f "/usr/local/bin/mihomo" ] && [ ! -f "$INSTALL_DIR/mihomo" ]; then
    echo "🔍 未检测到 Mihomo 核心，正在尝试自动安装..."
    if command -v brew &> /dev/null; then
        echo "🍺 检测到 Homebrew，正在通过 brew install mihomo 安装核心..."
        brew install mihomo || true
    fi

    if ! command -v mihomo &> /dev/null && [ ! -f "/opt/homebrew/bin/mihomo" ] && [ ! -f "/usr/local/bin/mihomo" ] && [ ! -f "$INSTALL_DIR/mihomo" ]; then
        ARCH="$(uname -m)"
        if [ "$ARCH" = "arm64" ]; then
            TARGET_ARCH="darwin-arm64"
        else
            TARGET_ARCH="darwin-amd64"
        fi
        echo "🌐 正在从 MetaCubeX 官方下载最新 Mihomo ($TARGET_ARCH) 核心..."
        TMP_GZ="/tmp/mihomo.gz"
        curl -sL --connect-timeout 8 "https://api.github.com/repos/MetaCubeX/mihomo/releases/latest" 2>/dev/null | grep "browser_download_url.*mihomo-${TARGET_ARCH}.*\.gz" | head -n 1 | cut -d '"' -f 4 | xargs -I {} curl -sL -o "$TMP_GZ" "{}" || true
        if [ ! -s "$TMP_GZ" ]; then
            curl -sL -o "$TMP_GZ" "https://github.com/MetaCubeX/mihomo/releases/download/v1.19.16/mihomo-${TARGET_ARCH}-v1.19.16.gz" || true
        fi
        if [ -s "$TMP_GZ" ]; then
            gzip -d -f "$TMP_GZ"
            cp -f "/tmp/mihomo" "$INSTALL_DIR/mihomo"
            chmod +x "$INSTALL_DIR/mihomo"
            rm -f "/tmp/mihomo"
            echo "✅ 已自动下载并安装 Mihomo 核心至: $INSTALL_DIR/mihomo"
        fi
    fi
else
    echo "✅ 已检测到系统中已安装的 Mihomo 核心"
fi

# 3. 编译 Release 二进制
cargo build --release --manifest-path "$REPO_DIR/Cargo.toml"

# 4. 同时安装到 ~/.local/bin 与 ~/Scripts，并直接提供 mm 命令
cp -f "$REPO_DIR/target/release/mihomo-tui" "$INSTALL_DIR/mihomo-tui"
cp -f "$REPO_DIR/target/release/mihomo-tui" "$INSTALL_DIR/mm"
cp -f "$REPO_DIR/target/release/mihomo-tui" "$SCRIPTS_DIR/mihomo-tui"
cp -f "$REPO_DIR/target/release/mihomo-tui" "$SCRIPTS_DIR/mm"

chmod +x "$INSTALL_DIR/mihomo-tui" "$INSTALL_DIR/mm" "$SCRIPTS_DIR/mihomo-tui" "$SCRIPTS_DIR/mm"

# 清理旧的 python 脚本
rm -f "$SCRIPTS_DIR/mihomo-tui.py" "$SCRIPTS_DIR/mihomo-cli.py" "$SCRIPTS_DIR/toggle-mihomo.sh"

echo "✅ 二进制程序与 'mm' 命令已覆盖更新至:"
echo "   • $INSTALL_DIR/mihomo-tui & $INSTALL_DIR/mm"
echo "   • $SCRIPTS_DIR/mihomo-tui & $SCRIPTS_DIR/mm"

# 5. 配置环境变量与快捷别名 (~/.zshrc 或 ~/.bashrc)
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
        sed -i '' '/alias mm=/d' "$SHELL_RC" 2>/dev/null || true
        echo "" >> "$SHELL_RC"
        echo '# Mihomo TUI 控制台快捷别名' >> "$SHELL_RC"
        echo 'alias mm="mihomo-tui"' >> "$SHELL_RC"
    fi
fi

echo ""
echo "🎉 安装与部署完成！"
echo "👉 现在输入 'mm' 即可直接启动全新的 Lazygit 风格 Dashboard！"
