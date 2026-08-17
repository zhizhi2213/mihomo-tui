use crate::api::*;
use std::collections::HashMap;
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
        // Fast configs check
        if let Ok(cfg) = self.client.get_configs().await {
            self.is_running = true;
            self.configs = cfg;
        } else {
            self.is_running = false;
        }

        if !self.is_running {
            return;
        }

        // Accurate leaf process memory from OS RSS
        self.memory_mb = get_process_memory_mb();

        // Always query connections on Overview & Connections tabs to calculate accurate real-time rate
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

fn get_process_memory_mb() -> f64 {
    // 1. Exact match on daemon name "mihomo"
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

    // 2. Fallback: filter for /opt/homebrew/bin/mihomo
    if let Ok(ps_all) = std::process::Command::new("ps")
        .args(["-eo", "rss,command"])
        .output()
    {
        let lines = String::from_utf8_lossy(&ps_all.stdout);
        for line in lines.lines() {
            if line.contains("/opt/homebrew/bin/mihomo") && !line.contains("sudo") {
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
