mod api;
mod app;
mod ui;

use api::MihomoClient;
use app::{
    dirs_local_config, find_active_network_service, find_available_configs, find_mihomo_bin,
    format_bytes, get_user_home, import_config_file, App, RightTab,
};
use clap::{Parser, Subcommand};
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use std::io;
use std::path::Path;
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

    /// Custom YAML configuration file path
    #[arg(short, long, env = "MIHOMO_CONFIG")]
    config: Option<String>,
}

#[derive(Subcommand)]
enum Commands {
    /// Launch the interactive TUI Dashboard (Default)
    Tui,
    /// Start the Mihomo core (supports -c / --config)
    Start {
        #[arg(short, long)]
        config: Option<String>,
    },
    /// Stop the Mihomo core
    Stop,
    /// Restart the Mihomo core (supports -c / --config)
    Restart {
        #[arg(short, long)]
        config: Option<String>,
    },
    /// Interactive selection or hot reload of YAML config
    Config {
        /// Optional path to YAML config file
        path: Option<String>,
    },
    /// Import / add a new YAML configuration file into ~/.config/mihomo
    Import {
        /// Path to the new YAML file
        path: String,
    },
    /// Alias for import
    Add {
        /// Path to the new YAML file
        path: String,
    },
    /// Display full system and core status
    Status,
    /// Test node latency / health check
    Test,
    /// Switch TUN mode (on, off, or toggle)
    Tun { state: Option<String> },
    /// Switch macOS system proxy (on, off, or toggle)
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
        Some(Commands::Start { config }) => {
            let cfg_path = config.or(cli.config);
            cmd_start(cfg_path.as_deref());
        }
        Some(Commands::Stop) => cmd_stop(),
        Some(Commands::Restart { config }) => {
            let cfg_path = config.or(cli.config);
            cmd_restart(cfg_path.as_deref());
        }
        Some(Commands::Config { path }) => {
            cmd_select_config(&client, path.as_deref()).await?;
        }
        Some(Commands::Import { path }) | Some(Commands::Add { path }) => {
            cmd_import_config(&client, &path).await?;
        }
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

fn resolve_config_path(custom_path: Option<&str>) -> (String, String) {
    let local_dir = dirs_local_config();
    let _ = std::fs::create_dir_all(&local_dir);

    if let Some(p) = custom_path {
        let abs_path = if p.starts_with('~') {
            let home = get_user_home();
            p.replacen('~', &home, 1)
        } else if Path::new(p).is_relative() {
            std::env::current_dir()
                .map(|cd| cd.join(p).to_string_lossy().to_string())
                .unwrap_or_else(|_| p.to_string())
        } else {
            p.to_string()
        };
        (local_dir, abs_path)
    } else {
        let configs = find_available_configs();
        let default_file = if !configs.is_empty() {
            configs[0].path.clone()
        } else {
            format!("{}/config.yaml", local_dir)
        };
        (local_dir, default_file)
    }
}

pub fn spawn_core(custom_config: Option<&str>) -> Result<String, String> {
    let (local_dir, target_config) = resolve_config_path(custom_config);

    if !Path::new(&target_config).exists() {
        return Err(format!("配置文件不存在: {}", target_config));
    }

    let mihomo_bin = find_mihomo_bin();
    if !Path::new(&mihomo_bin).exists()
        && std::process::Command::new("which")
            .arg(&mihomo_bin)
            .output()
            .map(|o| !o.status.success())
            .unwrap_or(true)
    {
        return Err("未在系统中找到 Mihomo 核心二进制，请先执行 `brew install mihomo`".to_string());
    }

    let log_file = std::fs::File::create("/tmp/mihomo_run.log").ok();
    let log_err = log_file.as_ref().and_then(|f| f.try_clone().ok());

    let mut cmd = std::process::Command::new("sudo");
    cmd.args([
        &mihomo_bin,
        "-d",
        &local_dir,
        "-f",
        &target_config,
    ]);

    if let Some(f) = log_file {
        cmd.stdout(f);
    } else {
        cmd.stdout(std::process::Stdio::null());
    }

    if let Some(f) = log_err {
        cmd.stderr(f);
    } else {
        cmd.stderr(std::process::Stdio::null());
    }

    match cmd.spawn() {
        Ok(_) => Ok(target_config),
        Err(e) => Err(format!("启动失败: {}", e)),
    }
}

pub fn stop_core() {
    let net_service = find_active_network_service();
    let _ = std::process::Command::new("networksetup")
        .args(["-setwebproxystate", &net_service, "off"])
        .output();
    let _ = std::process::Command::new("networksetup")
        .args(["-setsecurewebproxystate", &net_service, "off"])
        .output();
    let _ = std::process::Command::new("networksetup")
        .args(["-setsocksfirewallproxystate", &net_service, "off"])
        .output();

    if let Ok(out) = std::process::Command::new("pgrep").args(["-x", "mihomo"]).output() {
        let pids = String::from_utf8_lossy(&out.stdout);
        for pid in pids.split_whitespace() {
            let _ = std::process::Command::new("sudo").args(["kill", "-9", pid]).output();
        }
    }
}

fn cmd_start(custom_config: Option<&str>) {
    match spawn_core(custom_config) {
        Ok(target) => {
            println!("🟢 Mihomo 核心已启动 (TUN 模式已就绪)");
            println!("📁 当前加载配置: {}", target);
            println!("⚡ 核心二进制路径: {}", find_mihomo_bin());
        }
        Err(e) => eprintln!("❌ {}", e),
    }
}

fn cmd_stop() {
    stop_core();
    println!("🔴 Mihomo 核心已停止");
}

fn cmd_restart(custom_config: Option<&str>) {
    stop_core();
    std::thread::sleep(Duration::from_millis(800));
    cmd_start(custom_config);
    println!("🔄 Mihomo 核心已重启");
}

async fn cmd_import_config(
    client: &MihomoClient,
    raw_path: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    match import_config_file(raw_path) {
        Ok((name, dest_path)) => {
            println!("✅ 成功将 [{}] 导入至: {}", name, dest_path);
            println!("⏳ 正在尝试热重载新配置...");
            if let Err(_e) = client.reload_config(&dest_path).await {
                println!("⚠️ 核心当前未在运行，已保存配置。运行 `mm start` 即可加载该配置。");
            } else {
                println!("🎉 配置热重载成功，已立即生效！");
            }
        }
        Err(e) => {
            eprintln!("❌ 导入配置失败: {}", e);
        }
    }
    Ok(())
}

async fn cmd_select_config(
    client: &MihomoClient,
    path: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(p) = path {
        let abs = if p.starts_with('~') {
            let home = get_user_home();
            p.replacen('~', &home, 1)
        } else {
            p.to_string()
        };

        if !Path::new(&abs).exists() {
            eprintln!("❌ 配置文件不存在: {}", abs);
            return Ok(());
        }

        println!("⏳ 正在热重载配置: {}", abs);
        client.reload_config(&abs).await?;
        println!("✅ 配置文件热重载成功！");
        return Ok(());
    }

    let configs = find_available_configs();
    if configs.is_empty() {
        println!("⚠️ 未在 ~/.config/mihomo 目录下找到任何 YAML 配置文件");
        println!("💡 提示: 您可以使用 `mm import <路径>` 导入自定义 YAML 配置文件");
        return Ok(());
    }

    println!("\n📁 本地可用 YAML 配置文件列表 (~/.config/mihomo):");
    for (i, c) in configs.iter().enumerate() {
        println!(
            " {:2}) {:<25} [{:>7}]",
            i + 1,
            c.name,
            format_bytes(c.size_bytes)
        );
    }
    println!("  +) ➕ 导入新的外部 YAML 配置文件");
    println!("  0) 取消返回");

    use std::io::Write;
    print!("\n请选择要加载/热重载的配置 (输入编号或 + 导入): ");
    io::stdout().flush()?;

    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    let choice = input.trim();

    if choice == "0" || choice.is_empty() {
        return Ok(());
    }

    if choice == "+" {
        print!("请输入本地 YAML 文件的完整路径: ");
        io::stdout().flush()?;
        let mut p_in = String::new();
        io::stdin().read_line(&mut p_in)?;
        return cmd_import_config(client, p_in.trim()).await;
    }

    if let Ok(idx) = choice.parse::<usize>() {
        if idx > 0 && idx <= configs.len() {
            let selected = &configs[idx - 1];
            println!("⏳ 正在热重载配置 -> {} ({})", selected.name, selected.path);
            if let Err(_e) = client.reload_config(&selected.path).await {
                eprintln!("⚠️ 核心可能未运行，正在尝试重新启动核心并加载该配置...");
                cmd_restart(Some(&selected.path));
            } else {
                println!("✅ 成功热重载配置: {}", selected.name);
            }
        }
    }

    Ok(())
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
    let net_service = find_active_network_service();
    let enable = match state {
        Some("on") | Some("true") => true,
        Some("off") | Some("false") => false,
        _ => {
            let out = std::process::Command::new("networksetup")
                .args(["-getwebproxy", &net_service])
                .output()?;
            !String::from_utf8_lossy(&out.stdout).contains("Enabled: Yes")
        }
    };

    if enable {
        std::process::Command::new("networksetup").args(["-setwebproxy", &net_service, "127.0.0.1", "7890"]).output()?;
        std::process::Command::new("networksetup").args(["-setsecurewebproxy", &net_service, "127.0.0.1", "7890"]).output()?;
        std::process::Command::new("networksetup").args(["-setsocksfirewallproxy", &net_service, "127.0.0.1", "7891"]).output()?;
        std::process::Command::new("networksetup").args(["-setwebproxystate", &net_service, "on"]).output()?;
        std::process::Command::new("networksetup").args(["-setsecurewebproxystate", &net_service, "on"]).output()?;
        std::process::Command::new("networksetup").args(["-setsocksfirewallproxystate", &net_service, "on"]).output()?;
        println!("🌐 系统代理已开启 (网卡: {})", net_service);
    } else {
        std::process::Command::new("networksetup").args(["-setwebproxystate", &net_service, "off"]).output()?;
        std::process::Command::new("networksetup").args(["-setsecurewebproxystate", &net_service, "off"]).output()?;
        std::process::Command::new("networksetup").args(["-setsocksfirewallproxystate", &net_service, "off"]).output()?;
        println!("⚪️ 系统代理已关闭 (网卡: {})", net_service);
    }
    Ok(())
}

async fn cmd_mode(client: &MihomoClient, mode: &str) -> Result<(), reqwest::Error> {
    client.patch_configs(serde_json::json!({ "mode": mode })).await?;
    println!("🔀 分流模式已切换为: {}", mode.to_uppercase());
    Ok(())
}

// ==================== TUI Application Runner ====================

struct TerminalGuard;
impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen);
    }
}

async fn run_tui(client: MihomoClient) -> Result<(), Box<dyn std::error::Error>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let _guard = TerminalGuard;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new(client);

    let tick_rate = Duration::from_millis(300);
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
                    // Global Exit Hotkeys (Ctrl+C, Ctrl+D)
                    if (key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c'))
                        || (key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('d'))
                    {
                        break;
                    }

                    // 0. Help Modal Handler
                    if app.show_help_modal {
                        match key.code {
                            KeyCode::Esc | KeyCode::Char('?') | KeyCode::Char('q') | KeyCode::Enter | KeyCode::Char(' ') => {
                                app.show_help_modal = false;
                            }
                            _ => {}
                        }
                        continue;
                    }

                    // 1. Text input modal for importing new config
                    if app.is_importing_config {
                        match key.code {
                            KeyCode::Esc => {
                                app.is_importing_config = false;
                                app.import_input_buffer.clear();
                            }
                            KeyCode::Backspace => {
                                app.import_input_buffer.pop();
                            }
                            KeyCode::Char(c) => {
                                app.import_input_buffer.push(c);
                            }
                            KeyCode::Enter => {
                                let input_path = app.import_input_buffer.trim().to_string();
                                if !input_path.is_empty() {
                                    match import_config_file(&input_path) {
                                        Ok((name, dest)) => {
                                            app.reload_configs_list();
                                            match app.client.reload_config(&dest).await {
                                                Ok(_) => {
                                                    app.active_config_path = dest;
                                                    app.set_status(format!("✅ 成功导入并热重载: {}", name));
                                                    if let Ok(p) = app.client.get_proxies().await {
                                                        app.proxies = p.proxies;
                                                    }
                                                }
                                                Err(e) => {
                                                    app.set_status(format!("已导入但热重载失败: {}", e));
                                                }
                                            }
                                        }
                                        Err(e) => {
                                            app.set_status(format!("❌ 导入失败: {}", e));
                                        }
                                    }
                                }
                                app.is_importing_config = false;
                                app.is_selecting_config = false;
                                app.import_input_buffer.clear();
                            }
                            _ => {}
                        }
                        continue;
                    }

                    // 2. Selection modal for available local configs
                    if app.is_selecting_config {
                        let total_options = app.available_configs.len() + 1; // items + Add option
                        match key.code {
                            KeyCode::Esc | KeyCode::Char('q') => {
                                app.is_selecting_config = false;
                            }
                            KeyCode::Char('a') => {
                                app.is_importing_config = true;
                                app.import_input_buffer.clear();
                            }
                            KeyCode::Up | KeyCode::Char('k') => {
                                app.selected_config_idx = app.selected_config_idx.saturating_sub(1);
                            }
                            KeyCode::Down | KeyCode::Char('j') => {
                                if app.selected_config_idx + 1 < total_options {
                                    app.selected_config_idx += 1;
                                }
                            }
                            KeyCode::Enter => {
                                if app.selected_config_idx == app.available_configs.len() {
                                    // Clicked "Add new YAML config"
                                    app.is_importing_config = true;
                                    app.import_input_buffer.clear();
                                } else if let Some(target) = app.available_configs.get(app.selected_config_idx).cloned() {
                                    app.set_status(format!("正在热重载配置: {}...", target.name));
                                    match app.client.reload_config(&target.path).await {
                                        Ok(_) => {
                                            app.active_config_path = target.path.clone();
                                            app.set_status(format!("✅ 已成功热重载配置: {}", target.name));
                                            if let Ok(p) = app.client.get_proxies().await {
                                                app.proxies = p.proxies;
                                            }
                                        }
                                        Err(e) => {
                                            app.set_status(format!("❌ 热重载失败: {}", e));
                                        }
                                    }
                                    app.is_selecting_config = false;
                                }
                            }
                            _ => {}
                        }
                        continue;
                    }

                    // 3. Startup Prompt when core is not running
                    if !app.is_running && app.show_startup_prompt && !app.is_selecting_config && !app.is_importing_config {
                        match key.code {
                            KeyCode::Enter | KeyCode::Char('s') => {
                                match spawn_core(Some(&app.active_config_path)) {
                                    Ok(_) => {
                                        app.show_startup_prompt = false;
                                        app.set_status("🟢 Mihomo 核心已启动".to_string());
                                        tokio::time::sleep(Duration::from_millis(600)).await;
                                        app.refresh_data().await;
                                        let _ = terminal.clear();
                                    }
                                    Err(e) => {
                                        app.set_status(format!("❌ {}", e));
                                    }
                                }
                            }
                            KeyCode::Char('c') => {
                                app.reload_configs_list();
                                app.is_selecting_config = true;
                            }
                            KeyCode::Char('a') => {
                                app.is_importing_config = true;
                                app.import_input_buffer.clear();
                            }
                            KeyCode::Char('q') | KeyCode::Esc => break,
                            _ => {}
                        }
                        continue;
                    }

                    // 4. Global Hotkeys
                    match key.code {
                        KeyCode::Char('q') | KeyCode::Esc => break,
                        KeyCode::Char('?') => {
                            app.show_help_modal = true;
                            continue;
                        }
                        // Lazygit Style Panel Focusing
                        KeyCode::Char('1') => app.focused_panel = 1,
                        KeyCode::Char('2') => app.focused_panel = 2,
                        KeyCode::Char('3') => app.focused_panel = 3,
                        KeyCode::Char('4') => {
                            app.focused_panel = 4;
                            app.right_tab = RightTab::Nodes;
                        }
                        KeyCode::Char('5') => {
                            app.focused_panel = 4;
                            app.right_tab = RightTab::Connections;
                        }
                        KeyCode::Char('6') => {
                            app.focused_panel = 4;
                            app.right_tab = RightTab::Rules;
                        }
                        KeyCode::Char('7') => {
                            app.focused_panel = 4;
                            app.right_tab = RightTab::Logs;
                        }

                        // Cycle focus between left and right
                        KeyCode::Tab => {
                            if app.focused_panel < 4 {
                                app.focused_panel = 4;
                            } else {
                                app.focused_panel = 2;
                            }
                        }
                        KeyCode::Left | KeyCode::Char('h') => {
                            if app.focused_panel == 4 {
                                app.focused_panel = 2;
                            }
                        }
                        KeyCode::Right | KeyCode::Char('l') => {
                            if app.focused_panel < 4 {
                                app.focused_panel = 4;
                            }
                        }

                        // Switch configs & add
                        KeyCode::Char('c') => {
                            app.reload_configs_list();
                            app.is_selecting_config = true;
                        }
                        KeyCode::Char('a') => {
                            app.is_importing_config = true;
                            app.import_input_buffer.clear();
                        }

                        // List Cursor Movements (j / k / Up / Down)
                        KeyCode::Up | KeyCode::Char('k') => match app.focused_panel {
                            2 => {
                                app.group_index = app.group_index.saturating_sub(1);
                                app.node_index = 0;
                            }
                            3 => {
                                app.config_index = app.config_index.saturating_sub(1);
                            }
                            4 => match app.right_tab {
                                RightTab::Nodes => app.node_index = app.node_index.saturating_sub(1),
                                RightTab::Connections => app.conn_index = app.conn_index.saturating_sub(1),
                                RightTab::Rules => app.rule_index = app.rule_index.saturating_sub(1),
                                _ => {}
                            },
                            _ => {}
                        },
                        KeyCode::Down | KeyCode::Char('j') => match app.focused_panel {
                            2 => {
                                let total = app.get_sorted_groups().len();
                                if total > 0 && app.group_index + 1 < total {
                                    app.group_index += 1;
                                    app.node_index = 0;
                                }
                            }
                            3 => {
                                if app.config_index < 8 {
                                    app.config_index += 1;
                                }
                            }
                            4 => match app.right_tab {
                                RightTab::Nodes => {
                                    let groups = app.get_sorted_groups();
                                    if let Some(g_name) = groups.get(app.group_index) {
                                        if let Some(nodes) = app.proxies.get(g_name).and_then(|g| g.all.as_ref()) {
                                            if app.node_index + 1 < nodes.len() {
                                                app.node_index += 1;
                                            }
                                        }
                                    }
                                }
                                RightTab::Connections => {
                                    if app.conn_index + 1 < app.connections.connections.len() {
                                        app.conn_index += 1;
                                    }
                                }
                                RightTab::Rules => {
                                    if app.rule_index + 1 < app.rules.len() {
                                        app.rule_index += 1;
                                    }
                                }
                                _ => {}
                            },
                            _ => {}
                        },

                        // Space or Enter action (Lazygit Style)
                        KeyCode::Enter | KeyCode::Char(' ') => match app.focused_panel {
                            2 | 4 => {
                                if app.right_tab == RightTab::Nodes || app.focused_panel == 2 {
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
                            }
                            3 => match app.config_index {
                                0 => {
                                    app.reload_configs_list();
                                    app.is_selecting_config = true;
                                }
                                1 => {
                                    app.is_importing_config = true;
                                    app.import_input_buffer.clear();
                                }
                                2 => {
                                    let tun_now = app.configs.tun.as_ref().and_then(|t| t.enable).unwrap_or(false);
                                    let _ = app.client.patch_configs(serde_json::json!({ "tun": { "enable": !tun_now } })).await;
                                    app.set_status(format!("TUN 模式已 {}", if !tun_now { "开启" } else { "关闭" }));
                                }
                                3 => {
                                    let _ = app.client.patch_configs(serde_json::json!({ "mode": "rule" })).await;
                                    app.set_status("分流模式已切换为: RULE".to_string());
                                }
                                4 => {
                                    let _ = app.client.patch_configs(serde_json::json!({ "mode": "global" })).await;
                                    app.set_status("分流模式已切换为: GLOBAL".to_string());
                                }
                                5 => {
                                    let _ = app.client.patch_configs(serde_json::json!({ "mode": "direct" })).await;
                                    app.set_status("分流模式已切换为: DIRECT".to_string());
                                }
                                6 => {
                                    stop_core();
                                    tokio::time::sleep(Duration::from_millis(600)).await;
                                    let _ = spawn_core(Some(&app.active_config_path));
                                    app.set_status("核心已重启并加载配置".to_string());
                                    tokio::time::sleep(Duration::from_millis(600)).await;
                                    app.refresh_data().await;
                                    let _ = terminal.clear();
                                }
                                7 => {
                                    if app.is_running {
                                        stop_core();
                                        app.set_status("核心已停止".to_string());
                                        app.is_running = false;
                                        let _ = terminal.clear();
                                    } else {
                                        let _ = spawn_core(Some(&app.active_config_path));
                                        app.set_status("核心已启动".to_string());
                                        tokio::time::sleep(Duration::from_millis(600)).await;
                                        app.refresh_data().await;
                                        let _ = terminal.clear();
                                    }
                                }
                                8 => {
                                    let _ = app.client.close_all_connections().await;
                                    app.set_status("已清空所有活跃网络连接".to_string());
                                }
                                _ => {}
                            },
                            _ => {}
                        },

                        // Ping / Test Delay
                        KeyCode::Char('t') => {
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

                        // Toggle TUN
                        KeyCode::Char('T') => {
                            let tun_now = app.configs.tun.as_ref().and_then(|t| t.enable).unwrap_or(false);
                            let _ = app.client.patch_configs(serde_json::json!({ "tun": { "enable": !tun_now } })).await;
                            app.set_status(format!("TUN 模式已 {}", if !tun_now { "开启" } else { "关闭" }));
                        }

                        // Disconnect single
                        KeyCode::Char('d') => {
                            if app.right_tab == RightTab::Connections {
                                if let Some(c) = app.connections.connections.get(app.conn_index) {
                                    let cid = c.id.clone();
                                    let _ = app.client.close_connection(&cid).await;
                                    app.set_status(format!("已切断连接: {}", cid));
                                }
                            }
                        }

                        // Disconnect all
                        KeyCode::Char('C') => {
                            let _ = app.client.close_all_connections().await;
                            app.set_status("已清空所有网络连接".to_string());
                        }

                        // Restart Core
                        KeyCode::Char('r') => {
                            stop_core();
                            tokio::time::sleep(Duration::from_millis(600)).await;
                            let _ = spawn_core(Some(&app.active_config_path));
                            app.set_status("核心已重启并加载配置".to_string());
                            tokio::time::sleep(Duration::from_millis(600)).await;
                            app.refresh_data().await;
                            let _ = terminal.clear();
                        }

                        // Start Core
                        KeyCode::Char('s') => {
                            if !app.is_running {
                                match spawn_core(Some(&app.active_config_path)) {
                                    Ok(_) => {
                                        app.set_status("🟢 Mihomo 核心已启动".to_string());
                                        tokio::time::sleep(Duration::from_millis(600)).await;
                                        app.refresh_data().await;
                                        let _ = terminal.clear();
                                    }
                                    Err(e) => {
                                        app.set_status(format!("❌ {}", e));
                                    }
                                }
                            }
                        }

                        _ => {}
                    }
                }
            }
        }
    }

    Ok(())
}
