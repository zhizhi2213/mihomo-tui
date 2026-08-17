mod api;
mod app;
mod ui;

use api::MihomoClient;
use app::{format_bytes, App, Tab};
use clap::{Parser, Subcommand};
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use std::io;
use std::time::Duration;

#[derive(Parser)]
#[command(name = "mihomo-tui")]
#[command(author = "Zhao")]
#[command(version = "0.1.0")]
#[command(about = "A modern, beautiful, and blazing-fast Terminal UI Dashboard for Mihomo (Clash.Meta)")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// API Base URL (default: http://127.0.0.1:9090)
    #[arg(short, long, env = "MIHOMO_API", default_value = "http://127.0.0.1:9090")]
    api: String,
}

#[derive(Subcommand)]
enum Commands {
    /// Launch the interactive TUI Dashboard (Default)
    Tui,
    /// Start the Mihomo core
    Start,
    /// Stop the Mihomo core
    Stop,
    /// Restart the Mihomo core (sync config from iCloud)
    Restart,
    /// Display full system and core status
    Status,
    /// Test node latency / health check
    Test,
    /// Switch TUN mode (on, off, or toggle)
    Tun { state: Option<String> },
    /// Switch macOS Wi-Fi system proxy (on, off, or toggle)
    Sys { state: Option<String> },
    /// Switch rule mode to RULE
    Rule,
    /// Switch rule mode to GLOBAL
    Global,
    /// Switch rule mode to DIRECT
    Direct,
    /// Close and flush all active connections
    Flush,
    /// Open the MetaCubeXD Web Dashboard in browser
    Web,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let client = MihomoClient::new(&cli.api);

    match cli.command {
        Some(Commands::Start) => cmd_start(),
        Some(Commands::Stop) => cmd_stop(),
        Some(Commands::Restart) => cmd_restart(),
        Some(Commands::Status) => cmd_status(&client).await?,
        Some(Commands::Test) => cmd_test(&client).await?,
        Some(Commands::Tun { state }) => cmd_tun(&client, state.as_deref()).await?,
        Some(Commands::Sys { state }) => cmd_sys(state.as_deref())?,
        Some(Commands::Rule) => cmd_mode(&client, "rule").await?,
        Some(Commands::Global) => cmd_mode(&client, "global").await?,
        Some(Commands::Direct) => cmd_mode(&client, "direct").await?,
        Some(Commands::Flush) => {
            client.close_all_connections().await?;
            println!("🧹 已切断所有活跃连接");
        }
        Some(Commands::Web) => {
            let _ = std::process::Command::new("open")
                .arg("https://metacubex.github.io/metacubexd/#/overview")
                .spawn();
            println!("🌐 已在浏览器中打开 MetaCubeXD 控制面板");
        }
        Some(Commands::Tui) | None => {
            run_tui(client).await?;
        }
    }

    Ok(())
}

fn cmd_start() {
    let local_dir = dirs_local_config();
    let local_config = format!("{}/clashVerge.yaml", local_dir);
    let icloud_config = dirs_icloud_config();

    let _ = std::fs::create_dir_all(&local_dir);
    if std::path::Path::new(&icloud_config).exists() {
        let _ = std::fs::copy(&icloud_config, &local_config);
    }

    let _ = std::process::Command::new("sudo")
        .args(["/opt/homebrew/bin/mihomo", "-d", &local_dir, "-f", &local_config])
        .spawn();

    println!("🟢 Mihomo 核心已启动 (TUN 模式已就绪)");
}

fn cmd_stop() {
    let _ = std::process::Command::new("networksetup")
        .args(["-setwebproxystate", "Wi-Fi", "off"])
        .output();
    let _ = std::process::Command::new("sudo")
        .args(["killall", "mihomo"])
        .output();
    println!("🔴 Mihomo 核心已停止");
}

fn cmd_restart() {
    cmd_stop();
    std::thread::sleep(Duration::from_millis(800));
    cmd_start();
    println!("🔄 Mihomo 核心已重启 (已同步最新配置)");
}

async fn cmd_status(client: &MihomoClient) -> Result<(), reqwest::Error> {
    if client.get_version().await.is_err() {
        println!("🔴 Mihomo 核心未在运行");
        return Ok(());
    }

    let ver = client.get_version().await.unwrap_or_default();
    let cfg = client.get_configs().await.unwrap_or_default();
    let conns = client.get_connections().await.unwrap_or_default();

    println!("================== 🖥 Mihomo 核心系统详情 ==================");
    println!(" 运行状态: 🟢 正常运行中        核心版本: Meta {}", ver.version.unwrap_or_default());
    println!(" 分流模式: {}                   TUN 模式: {}", 
        cfg.mode.as_deref().unwrap_or("rule").to_uppercase(),
        if cfg.tun.and_then(|t| t.enable).unwrap_or(false) { "🟢 开启" } else { "⚪️ 关闭" }
    );
    println!(" 活跃连接: {} 个连接          总上传: {}", conns.connections.len(), format_bytes(conns.upload_total));
    println!(" 总下载量: {}", format_bytes(conns.download_total));
    println!(" Web 面板: https://metacubex.github.io/metacubexd/#/overview");
    println!("============================================================");
    Ok(())
}

async fn cmd_test(client: &MihomoClient) -> Result<(), reqwest::Error> {
    println!("⏳ 正在对节点进行延迟测速...");
    let proxies = client.get_proxies().await?.proxies;
    for (name, p) in proxies {
        if p.item_type.as_deref() == Some("URLTest") || p.item_type.as_deref() == Some("Selector") {
            let res = client.test_group_delay(&name, "http://www.gstatic.com/generate_204", 3000).await;
            if let Ok(delays) = res {
                println!("\n✅ [{}] 测速结果:", name);
                for (node, d) in delays {
                    println!("  • {:<30} -> {} ms", node, d);
                }
            }
        }
    }
    Ok(())
}

async fn cmd_tun(client: &MihomoClient, state: Option<&str>) -> Result<(), reqwest::Error> {
    let enable = match state {
        Some("on") | Some("true") => true,
        Some("off") | Some("false") => false,
        _ => {
            let cfg = client.get_configs().await.unwrap_or_default();
            !cfg.tun.and_then(|t| t.enable).unwrap_or(false)
        }
    };
    client.patch_configs(serde_json::json!({ "tun": { "enable": enable } })).await?;
    println!("TUN 模式已 {}", if enable { "🟢 开启" } else { "🔴 关闭" });
    Ok(())
}

fn cmd_sys(state: Option<&str>) -> Result<(), Box<dyn std::error::Error>> {
    let enable = match state {
        Some("on") | Some("true") => true,
        Some("off") | Some("false") => false,
        _ => {
            let out = std::process::Command::new("networksetup")
                .args(["-getwebproxy", "Wi-Fi"])
                .output()?;
            !String::from_utf8_lossy(&out.stdout).contains("Enabled: Yes")
        }
    };

    if enable {
        std::process::Command::new("networksetup").args(["-setwebproxy", "Wi-Fi", "127.0.0.1", "7890"]).output()?;
        std::process::Command::new("networksetup").args(["-setsecurewebproxy", "Wi-Fi", "127.0.0.1", "7890"]).output()?;
        std::process::Command::new("networksetup").args(["-setsocksfirewallproxy", "Wi-Fi", "127.0.0.1", "7891"]).output()?;
        std::process::Command::new("networksetup").args(["-setwebproxystate", "Wi-Fi", "on"]).output()?;
        std::process::Command::new("networksetup").args(["-setsecurewebproxystate", "Wi-Fi", "on"]).output()?;
        std::process::Command::new("networksetup").args(["-setsocksfirewallproxystate", "Wi-Fi", "on"]).output()?;
        println!("🌐 Wi-Fi 系统代理已开启");
    } else {
        std::process::Command::new("networksetup").args(["-setwebproxystate", "Wi-Fi", "off"]).output()?;
        std::process::Command::new("networksetup").args(["-setsecurewebproxystate", "Wi-Fi", "off"]).output()?;
        std::process::Command::new("networksetup").args(["-setsocksfirewallproxystate", "Wi-Fi", "off"]).output()?;
        println!("⚪️ Wi-Fi 系统代理已关闭");
    }
    Ok(())
}

async fn cmd_mode(client: &MihomoClient, mode: &str) -> Result<(), reqwest::Error> {
    client.patch_configs(serde_json::json!({ "mode": mode })).await?;
    println!("🔀 分流模式已切换为: {}", mode.to_uppercase());
    Ok(())
}

fn dirs_local_config() -> String {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/Users/zhao".to_string());
    format!("{}/.config/mihomo", home)
}

fn dirs_icloud_config() -> String {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/Users/zhao".to_string());
    format!("{}/Library/Mobile Documents/com~apple~CloudDocs/config/clashVerge.yaml", home)
}

// ==================== TUI Application Runner ====================

async fn run_tui(client: MihomoClient) -> Result<(), Box<dyn std::error::Error>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new(client);

    let tick_rate = Duration::from_millis(400);
    let mut last_tick = std::time::Instant::now();

    loop {
        if last_tick.elapsed() >= tick_rate {
            app.refresh_data().await;
            last_tick = std::time::Instant::now();
        }

        terminal.draw(|f| ui::draw_ui(f, &app))?;

        let timeout = tick_rate.saturating_sub(last_tick.elapsed());
        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Char('q') | KeyCode::Esc => break,
                        KeyCode::Tab => {
                            let next = (app.active_tab.index() + 1) % 6;
                            app.active_tab = Tab::from_index(next);
                        }
                        KeyCode::Char('1') => app.active_tab = Tab::Overview,
                        KeyCode::Char('2') => app.active_tab = Tab::Proxies,
                        KeyCode::Char('3') => app.active_tab = Tab::Connections,
                        KeyCode::Char('4') => app.active_tab = Tab::Rules,
                        KeyCode::Char('5') => app.active_tab = Tab::Logs,
                        KeyCode::Char('6') => app.active_tab = Tab::Config,

                        KeyCode::Up | KeyCode::Char('k') => match app.active_tab {
                            Tab::Proxies => app.node_index = app.node_index.saturating_sub(1),
                            Tab::Connections => app.conn_index = app.conn_index.saturating_sub(1),
                            Tab::Rules => app.rule_index = app.rule_index.saturating_sub(1),
                            Tab::Config => app.config_index = app.config_index.saturating_sub(1),
                            _ => {}
                        },
                        KeyCode::Down | KeyCode::Char('j') => match app.active_tab {
                            Tab::Proxies => app.node_index = app.node_index.saturating_add(1),
                            Tab::Connections => app.conn_index = app.conn_index.saturating_add(1),
                            Tab::Rules => app.rule_index = app.rule_index.saturating_add(1),
                            Tab::Config => app.config_index = app.config_index.saturating_add(1),
                            _ => {}
                        },
                        KeyCode::Left | KeyCode::Char('h') => {
                            if app.active_tab == Tab::Proxies {
                                app.group_index = app.group_index.saturating_sub(1);
                                app.node_index = 0;
                            }
                        }
                        KeyCode::Right | KeyCode::Char('l') => {
                            if app.active_tab == Tab::Proxies {
                                app.group_index = app.group_index.saturating_add(1);
                                app.node_index = 0;
                            }
                        }
                        KeyCode::Enter => match app.active_tab {
                            Tab::Proxies => {
                                let groups = app.get_sorted_groups();
                                if let Some(g_name) = groups.get(app.group_index) {
                                    if let Some(nodes) = app.proxies.get(g_name).and_then(|g| g.all.as_ref()) {
                                        if let Some(target) = nodes.get(app.node_index) {
                                            let _ = app.client.set_proxy(g_name, target).await;
                                            app.set_status(format!("已切换 [{}] -> {}", g_name, target));
                                            if let Ok(resp) = app.client.get_proxies().await {
                                                app.proxies = resp.proxies;
                                            }
                                        }
                                    }
                                }
                            }
                            Tab::Config => match app.config_index {
                                0 => {
                                    let tun_now = app.configs.tun.as_ref().and_then(|t| t.enable).unwrap_or(false);
                                    let _ = app.client.patch_configs(serde_json::json!({ "tun": { "enable": !tun_now } })).await;
                                    app.set_status(format!("TUN 模式已 {}", if !tun_now { "开启" } else { "关闭" }));
                                }
                                1 => {
                                    let _ = app.client.patch_configs(serde_json::json!({ "mode": "rule" })).await;
                                    app.set_status("分流模式已切换为: RULE".to_string());
                                }
                                2 => {
                                    let _ = app.client.patch_configs(serde_json::json!({ "mode": "global" })).await;
                                    app.set_status("分流模式已切换为: GLOBAL".to_string());
                                }
                                3 => {
                                    let _ = app.client.patch_configs(serde_json::json!({ "mode": "direct" })).await;
                                    app.set_status("分流模式已切换为: DIRECT".to_string());
                                }
                                4 => {
                                    let _ = cmd_sys(None);
                                    app.set_status("系统代理状态已切换".to_string());
                                }
                                5 => {
                                    cmd_restart();
                                    app.set_status("核心已重启并同步配置".to_string());
                                }
                                6 => {
                                    if app.is_running {
                                        cmd_stop();
                                        app.set_status("核心已停止".to_string());
                                    } else {
                                        cmd_start();
                                        app.set_status("核心已启动".to_string());
                                    }
                                }
                                7 => {
                                    let _ = app.client.close_all_connections().await;
                                    app.set_status("已清空所有活跃网络连接".to_string());
                                }
                                8 => {
                                    let _ = std::process::Command::new("open")
                                        .arg("https://metacubex.github.io/metacubexd/#/overview")
                                        .spawn();
                                    app.set_status("已在浏览器中打开 Web 面板".to_string());
                                }
                                _ => {}
                            },
                            _ => {}
                        },
                        KeyCode::Char('t') => {
                            if app.active_tab == Tab::Proxies {
                                let groups = app.get_sorted_groups();
                                if let Some(g_name) = groups.get(app.group_index) {
                                    app.set_status(format!("正在测速 [{}] 策略组...", g_name));
                                    let client_clone = app.client.clone();
                                    let g_clone = g_name.clone();
                                    tokio::spawn(async move {
                                        let _ = client_clone
                                            .test_group_delay(&g_clone, "http://www.gstatic.com/generate_204", 3000)
                                            .await;
                                    });
                                }
                            }
                        }
                        KeyCode::Char('T') => {
                            let tun_now = app.configs.tun.as_ref().and_then(|t| t.enable).unwrap_or(false);
                            let _ = app.client.patch_configs(serde_json::json!({ "tun": { "enable": !tun_now } })).await;
                            app.set_status(format!("TUN 模式已 {}", if !tun_now { "开启" } else { "关闭" }));
                        }
                        KeyCode::Char('d') => {
                            if app.active_tab == Tab::Connections {
                                if let Some(c) = app.connections.connections.get(app.conn_index) {
                                    let cid = c.id.clone();
                                    let _ = app.client.close_connection(&cid).await;
                                    app.set_status(format!("已切断连接: {}", cid));
                                }
                            }
                        }
                        KeyCode::Char('C') => {
                            let _ = app.client.close_all_connections().await;
                            app.set_status("已清空所有网络连接".to_string());
                        }
                        KeyCode::Char('r') => {
                            cmd_restart();
                            app.set_status("核心已重启并同步配置".to_string());
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    Ok(())
}
