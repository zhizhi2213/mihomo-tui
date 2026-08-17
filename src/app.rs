use crate::api::*;
use std::collections::HashMap;
use std::path::Path;
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Overview,
    Proxies,
    Connections,
    Rules,
    Logs,
    Config,
}

impl Tab {
    pub fn all() -> &'static [Tab] {
        &[
            Tab::Overview,
            Tab::Proxies,
            Tab::Connections,
            Tab::Rules,
            Tab::Logs,
            Tab::Config,
        ]
    }

    pub fn title(&self) -> &'static str {
        match self {
            Tab::Overview => "1. 概览 (Overview)",
            Tab::Proxies => "2. 策略与节点 (Proxies)",
            Tab::Connections => "3. 连接管理 (Conns)",
            Tab::Rules => "4. 规则列表 (Rules)",
            Tab::Logs => "5. 实时日志 (Logs)",
            Tab::Config => "6. 控制设置 (Config)",
        }
    }

    pub fn index(&self) -> usize {
        match self {
            Tab::Overview => 0,
            Tab::Proxies => 1,
            Tab::Connections => 2,
            Tab::Rules => 3,
            Tab::Logs => 4,
            Tab::Config => 5,
        }
    }

    pub fn from_index(idx: usize) -> Self {
        match idx % 6 {
            0 => Tab::Overview,
            1 => Tab::Proxies,
            2 => Tab::Connections,
            3 => Tab::Rules,
            4 => Tab::Logs,
            _ => Tab::Config,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ConfigFile {
    pub name: String,
    pub path: String,
    pub size_bytes: u64,
}

pub struct App {
    pub client: MihomoClient,
    pub active_tab: Tab,
    pub is_running: bool,
    pub configs: Configs,
    pub proxies: HashMap<String, ProxyItem>,
    pub connections: ConnectionsResponse,
    pub rules: Vec<RuleItem>,
    pub memory_mb: f64,
    pub status_message: Option<(String, Instant)>,

    // Proxies Tab Navigation
    pub group_index: usize,
    pub node_index: usize,

    // Connections Tab Navigation
    pub conn_index: usize,

    // Rules Tab Navigation
    pub rule_index: usize,

    // Config Tab Navigation
    pub config_index: usize,

    // Custom YAML Configs Selection & Import
    pub available_configs: Vec<ConfigFile>,
    pub selected_config_idx: usize,
    pub active_config_path: String,
    pub is_selecting_config: bool,
    pub is_importing_config: bool,
    pub import_input_buffer: String,
    pub show_startup_prompt: bool,

    // Traffic tracking
    pub upload_history: Vec<u64>,
    pub download_history: Vec<u64>,
    pub current_up_rate: u64,
    pub current_down_rate: u64,
    pub prev_upload_total: u64,
    pub prev_download_total: u64,
    pub last_tick: Instant,
}

impl App {
    pub fn new(client: MihomoClient) -> Self {
        let configs_list = find_available_configs();
        let default_config = configs_list
            .first()
            .map(|c| c.path.clone())
            .unwrap_or_else(|| dirs_local_config() + "/config.yaml");

        Self {
            client,
            active_tab: Tab::Overview,
            is_running: false,
            configs: Configs::default(),
            proxies: HashMap::new(),
            connections: ConnectionsResponse {
                download_total: 0,
                upload_total: 0,
                connections: Vec::new(),
            },
            rules: Vec::new(),
            memory_mb: 0.0,
            status_message: None,
            group_index: 0,
            node_index: 0,
            conn_index: 0,
            rule_index: 0,
            config_index: 0,
            available_configs: configs_list,
            selected_config_idx: 0,
            active_config_path: default_config,
            is_selecting_config: false,
            is_importing_config: false,
            import_input_buffer: String::new(),
            show_startup_prompt: true,
            upload_history: vec![0; 40],
            download_history: vec![0; 40],
            current_up_rate: 0,
            current_down_rate: 0,
            prev_upload_total: 0,
            prev_download_total: 0,
            last_tick: Instant::now(),
        }
    }

    pub fn set_status(&mut self, msg: String) {
        self.status_message = Some((msg, Instant::now()));
    }

    pub fn get_status(&self) -> Option<&str> {
        if let Some((msg, time)) = &self.status_message {
            if time.elapsed().as_secs() < 3 {
                return Some(msg.as_str());
            }
        }
        None
    }

    pub fn reload_configs_list(&mut self) {
        self.available_configs = find_available_configs();
    }

    pub fn get_sorted_groups(&self) -> Vec<String> {
        let mut groups: Vec<String> = self
            .proxies
            .iter()
            .filter(|(_, p)| {
                let t = p.item_type.as_deref().unwrap_or("");
                t == "Selector" || t == "URLTest" || t == "Fallback"
            })
            .map(|(k, _)| k.clone())
            .collect();
        groups.sort();
        groups
    }

    pub async fn refresh_data(&mut self) {
        if let Ok(cfg) = self.client.get_configs().await {
            self.is_running = true;
            self.configs = cfg;
        } else {
            self.is_running = false;
        }

        if !self.is_running {
            return;
        }

        self.memory_mb = get_process_memory_mb();

        if self.active_tab == Tab::Overview || self.active_tab == Tab::Connections {
            if let Ok(conns) = self.client.get_connections().await {
                let now = Instant::now();
                let elapsed = now.duration_since(self.last_tick).as_secs_f64();
                if elapsed >= 0.3 {
                    if self.prev_upload_total > 0 && conns.upload_total >= self.prev_upload_total {
                        let up_diff = ((conns.upload_total - self.prev_upload_total) as f64 / elapsed) as u64;
                        self.current_up_rate = up_diff;
                        self.upload_history.remove(0);
                        self.upload_history.push(up_diff);
                    }
                    if self.prev_download_total > 0 && conns.download_total >= self.prev_download_total {
                        let down_diff = ((conns.download_total - self.prev_download_total) as f64 / elapsed) as u64;
                        self.current_down_rate = down_diff;
                        self.download_history.remove(0);
                        self.download_history.push(down_diff);
                    }
                    self.prev_upload_total = conns.upload_total;
                    self.prev_download_total = conns.download_total;
                    self.last_tick = now;
                }
                self.connections = conns;
            }
        }

        match self.active_tab {
            Tab::Proxies => {
                if let Ok(resp) = self.client.get_proxies().await {
                    self.proxies = resp.proxies;
                }
            }
            Tab::Rules => {
                if self.rules.is_empty() {
                    if let Ok(resp) = self.client.get_rules().await {
                        self.rules = resp.rules;
                    }
                }
            }
            _ => {}
        }
    }
}

pub fn format_bytes(bytes: u64) -> String {
    if bytes == 0 {
        return "0 B".to_string();
    }
    let units = ["B", "KB", "MB", "GB", "TB"];
    let mut b = bytes as f64;
    let mut idx = 0;
    while b >= 1024.0 && idx < units.len() - 1 {
        b /= 1024.0;
        idx += 1;
    }
    format!("{:.1} {}", b, units[idx])
}

pub fn find_available_configs() -> Vec<ConfigFile> {
    let mut list = Vec::new();
    let local_dir = dirs_local_config();

    if let Ok(entries) = std::fs::read_dir(&local_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if is_yaml_file(&path) {
                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                    let path_str = path.to_string_lossy().to_string();
                    let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
                    list.push(ConfigFile {
                        name: name.to_string(),
                        path: path_str,
                        size_bytes: size,
                    });
                }
            }
        }
    }

    list.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    list
}

pub fn import_config_file(raw_source_path: &str) -> Result<(String, String), String> {
    let home = get_user_home();
    let expanded = if raw_source_path.starts_with('~') {
        raw_source_path.replacen('~', &home, 1)
    } else {
        raw_source_path.to_string()
    };

    let src = Path::new(&expanded);
    if !src.exists() {
        return Err(format!("源文件不存在: {}", expanded));
    }
    if !is_yaml_file(src) {
        return Err("文件必须是 .yaml 或 .yml 格式".to_string());
    }

    let file_name = src
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("无效的文件名")?;

    let dest_dir = dirs_local_config();
    let _ = std::fs::create_dir_all(&dest_dir);
    let dest_path = format!("{}/{}", dest_dir, file_name);

    if let Err(e) = std::fs::copy(src, &dest_path) {
        return Err(format!("复制文件失败: {}", e));
    }

    Ok((file_name.to_string(), dest_path))
}

fn is_yaml_file(path: &Path) -> bool {
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        ext.eq_ignore_ascii_case("yaml") || ext.eq_ignore_ascii_case("yml")
    } else {
        false
    }
}

pub fn get_user_home() -> String {
    std::env::var("HOME").unwrap_or_else(|_| {
        std::env::var("USER")
            .map(|u| format!("/Users/{}", u))
            .unwrap_or_else(|_| "/tmp".to_string())
    })
}

pub fn dirs_local_config() -> String {
    format!("{}/.config/mihomo", get_user_home())
}

pub fn find_mihomo_bin() -> String {
    if let Ok(p) = std::env::var("MIHOMO_BIN") {
        if Path::new(&p).exists() {
            return p;
        }
    }
    let candidates = [
        "/opt/homebrew/bin/mihomo", // Apple Silicon Homebrew
        "/usr/local/bin/mihomo",    // Intel Mac Homebrew
        "/usr/bin/mihomo",
    ];
    for c in candidates {
        if Path::new(c).exists() {
            return c.to_string();
        }
    }
    if let Ok(out) = std::process::Command::new("which").arg("mihomo").output() {
        let p = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if !p.is_empty() && Path::new(&p).exists() {
            return p;
        }
    }
    let local_p = format!("{}/.local/bin/mihomo", get_user_home());
    if Path::new(&local_p).exists() {
        return local_p;
    }
    // Fallback to standard command
    "mihomo".to_string()
}

pub fn find_active_network_service() -> String {
    if let Ok(out) = std::process::Command::new("networksetup").args(["-listallnetworkservices"]).output() {
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('*') || trimmed.contains("denote") {
                continue;
            }
            if trimmed.eq_ignore_ascii_case("Wi-Fi") {
                return trimmed.to_string();
            }
        }
        for line in text.lines() {
            let trimmed = line.trim();
            if !trimmed.is_empty() && !trimmed.starts_with('*') && !trimmed.contains("denote") {
                return trimmed.to_string();
            }
        }
    }
    "Wi-Fi".to_string()
}

fn get_process_memory_mb() -> f64 {
    let output = std::process::Command::new("pgrep")
        .args(["-x", "mihomo"])
        .output();
    if let Ok(out) = output {
        let pids = String::from_utf8_lossy(&out.stdout);
        for pid in pids.split_whitespace() {
            if let Ok(ps_out) = std::process::Command::new("ps")
                .args(["-o", "rss=", "-p", pid])
                .output()
            {
                let rss_str = String::from_utf8_lossy(&ps_out.stdout);
                if let Ok(rss_kb) = rss_str.trim().parse::<f64>() {
                    if rss_kb > 1024.0 {
                        return rss_kb / 1024.0;
                    }
                }
            }
        }
    }

    if let Ok(ps_all) = std::process::Command::new("ps")
        .args(["-eo", "rss,command"])
        .output()
    {
        let lines = String::from_utf8_lossy(&ps_all.stdout);
        for line in lines.lines() {
            if line.contains("mihomo") && !line.contains("sudo") && !line.contains("mihomo-tui") {
                if let Some(rss_str) = line.split_whitespace().next() {
                    if let Ok(rss_kb) = rss_str.parse::<f64>() {
                        return rss_kb / 1024.0;
                    }
                }
            }
        }
    }

    0.0
}
