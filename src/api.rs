use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Duration;

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct VersionInfo {
    pub meta: Option<bool>,
    pub version: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct TunConfig {
    pub enable: Option<bool>,
    pub device: Option<String>,
    pub stack: Option<String>,
    #[serde(rename = "inet4-address")]
    pub inet4_address: Option<Vec<String>>,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct Configs {
    pub port: Option<u16>,
    #[serde(rename = "socks-port")]
    pub socks_port: Option<u16>,
    #[serde(rename = "mixed-port")]
    pub mixed_port: Option<u16>,
    pub mode: Option<String>,
    #[serde(rename = "log-level")]
    pub log_level: Option<String>,
    pub tun: Option<TunConfig>,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct ProxyHistory {
    pub time: Option<String>,
    pub delay: u64,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct ProxyItem {
    pub name: Option<String>,
    #[serde(rename = "type")]
    pub item_type: Option<String>,
    pub now: Option<String>,
    pub all: Option<Vec<String>>,
    pub history: Option<Vec<ProxyHistory>>,
    pub udp: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct ProxiesResponse {
    pub proxies: HashMap<String, ProxyItem>,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct ConnectionMetadata {
    pub network: Option<String>,
    #[serde(rename = "type")]
    pub conn_type: Option<String>,
    #[serde(rename = "sourceIP")]
    pub source_ip: Option<String>,
    #[serde(rename = "destinationIP")]
    pub destination_ip: Option<String>,
    #[serde(rename = "destinationPort")]
    pub destination_port: Option<String>,
    pub host: Option<String>,
    #[serde(rename = "processPath")]
    pub process_path: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct ConnectionItem {
    pub id: String,
    pub metadata: ConnectionMetadata,
    pub upload: u64,
    pub download: u64,
    pub start: Option<String>,
    pub chains: Vec<String>,
    pub rule: Option<String>,
    #[serde(rename = "rulePayload")]
    pub rule_payload: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct ConnectionsResponse {
    #[serde(rename = "downloadTotal")]
    pub download_total: u64,
    #[serde(rename = "uploadTotal")]
    pub upload_total: u64,
    pub connections: Vec<ConnectionItem>,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct RuleItem {
    #[serde(rename = "type")]
    pub rule_type: String,
    pub payload: String,
    pub proxy: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct RulesResponse {
    pub rules: Vec<RuleItem>,
}

#[derive(Debug, Clone)]
pub struct MihomoClient {
    base_url: String,
    client: reqwest::Client,
}

impl MihomoClient {
    pub fn new(base_url: &str) -> Self {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_millis(500))
            .no_proxy()
            .build()
            .unwrap_or_default();
        Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            client,
        }
    }

    pub async fn get_version(&self) -> Result<VersionInfo, reqwest::Error> {
        let url = format!("{}/version", self.base_url);
        self.client.get(&url).send().await?.json().await
    }

    pub async fn get_configs(&self) -> Result<Configs, reqwest::Error> {
        let url = format!("{}/configs", self.base_url);
        self.client.get(&url).send().await?.json().await
    }

    pub async fn patch_configs(&self, value: serde_json::Value) -> Result<(), reqwest::Error> {
        let url = format!("{}/configs", self.base_url);
        self.client.patch(&url).json(&value).send().await?;
        Ok(())
    }

    pub async fn get_proxies(&self) -> Result<ProxiesResponse, reqwest::Error> {
        let url = format!("{}/proxies", self.base_url);
        self.client.get(&url).send().await?.json().await
    }

    pub async fn set_proxy(&self, group: &str, node: &str) -> Result<(), reqwest::Error> {
        let encoded_group = urlencoding::encode(group);
        let url = format!("{}/proxies/{}", self.base_url, encoded_group);
        let payload = serde_json::json!({ "name": node });
        self.client.put(&url).json(&payload).send().await?;
        Ok(())
    }

    pub async fn test_group_delay(
        &self,
        group: &str,
        test_url: &str,
        timeout_ms: u64,
    ) -> Result<HashMap<String, u64>, reqwest::Error> {
        let encoded_group = urlencoding::encode(group);
        let url = format!(
            "{}/group/{}/delay?url={}&timeout={}",
            self.base_url, encoded_group, test_url, timeout_ms
        );
        let client_long = reqwest::Client::builder()
            .timeout(Duration::from_millis(timeout_ms + 2000))
            .no_proxy()
            .build()
            .unwrap_or_default();
        client_long.get(&url).send().await?.json().await
    }

    pub async fn get_connections(&self) -> Result<ConnectionsResponse, reqwest::Error> {
        let url = format!("{}/connections", self.base_url);
        self.client.get(&url).send().await?.json().await
    }

    pub async fn close_connection(&self, id: &str) -> Result<(), reqwest::Error> {
        let url = format!("{}/connections/{}", self.base_url, id);
        self.client.delete(&url).send().await?;
        Ok(())
    }

    pub async fn close_all_connections(&self) -> Result<(), reqwest::Error> {
        let url = format!("{}/connections", self.base_url);
        self.client.delete(&url).send().await?;
        Ok(())
    }

    pub async fn get_rules(&self) -> Result<RulesResponse, reqwest::Error> {
        let url = format!("{}/rules", self.base_url);
        self.client.get(&url).send().await?.json().await
    }

    pub async fn reload_config(&self, path: &str) -> Result<(), reqwest::Error> {
        let url = format!("{}/configs?force=true", self.base_url);
        let payload = serde_json::json!({ "path": path });
        self.client.put(&url).json(&payload).send().await?;
        Ok(())
    }
}
