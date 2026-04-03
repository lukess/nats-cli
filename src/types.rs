use serde::{Deserialize, Serialize};

/// Server general information (varz)
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Varz {
    pub server_id: String,
    pub server_name: String,
    pub version: String,
    pub proto: Option<i32>,
    pub git_commit: Option<String>,
    pub go: Option<String>,
    pub host: String,
    pub port: i32,
    pub auth_required: Option<bool>,
    pub tls_required: Option<bool>,
    pub tls_verify: Option<bool>,
    pub max_connections: Option<i64>,
    pub max_payload: i64,
    pub max_pending: Option<i64>,
    pub max_control_line: Option<i64>,
    pub max_subscriptions: Option<i64>,
    pub ping_interval: Option<i64>,
    pub ping_max: Option<i32>,
    pub http_host: Option<String>,
    pub http_port: Option<i32>,
    pub http_base_path: Option<String>,
    pub https_port: Option<i32>,
    pub cluster: Option<ClusterInfo>,
    pub gateway: Option<GatewayInfo>,
    pub leaf: Option<LeafInfo>,
    pub jetstream: Option<JetStreamConfig>,
    pub connect_urls: Option<Vec<String>>,
    pub ws_connect_urls: Option<Vec<String>>,
    pub now: String,
    pub uptime: String,
    pub mem: i64,
    pub cores: i32,
    pub gomaxprocs: Option<i32>,
    pub cpu: f64,
    pub connections: i64,
    pub total_connections: i64,
    pub routes: Option<i64>,
    pub remotes: Option<i64>,
    pub leafnodes: Option<i64>,
    pub in_msgs: i64,
    pub out_msgs: i64,
    pub in_bytes: i64,
    pub out_bytes: i64,
    pub slow_consumers: i64,
    pub subscriptions: i64,
    pub config_load_time: Option<String>,
    pub system_account: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct ClusterInfo {
    pub name: Option<String>,
    pub host: Option<String>,
    pub port: Option<i32>,
    pub cluster_port: Option<i32>,
    pub auth_timeout: Option<i32>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct GatewayInfo {
    pub name: Option<String>,
    pub host: Option<String>,
    pub port: Option<i32>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LeafInfo {
    pub host: Option<String>,
    pub port: Option<i32>,
    pub auth_timeout: Option<i32>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct JetStreamConfig {
    pub max_memory: Option<i64>,
    pub max_storage: Option<i64>,
    pub store_dir: Option<String>,
    pub domain: Option<String>,
}

/// Connection information (connz)
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Connz {
    pub server_id: String,
    pub now: String,
    pub num_connections: i64,
    pub total: i64,
    pub offset: i64,
    pub limit: i64,
    pub connections: Option<Vec<ConnectionInfo>>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct ConnectionInfo {
    pub cid: i64,
    pub kind: Option<String>,
    pub r#type: Option<String>,
    pub ip: String,
    pub port: i32,
    pub start: String,
    pub last_activity: String,
    pub rtt: Option<String>,
    pub uptime: String,
    pub idle: String,
    pub pending_bytes: i64,
    pub in_msgs: i64,
    pub out_msgs: i64,
    pub in_bytes: i64,
    pub out_bytes: i64,
    pub subscriptions: i32,
    pub name: Option<String>,
    pub lang: Option<String>,
    pub version: Option<String>,
    pub tls_version: Option<String>,
    pub tls_cipher_suite: Option<String>,
    pub authorized_user: Option<String>,
    pub account: Option<String>,
    pub subscriptions_list: Option<Vec<String>>,
    pub subscriptions_list_detail: Option<Vec<SubscriptionDetail>>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct SubscriptionDetail {
    pub subject: String,
    pub qgroup: Option<String>,
    pub sid: String,
    pub msgs: i64,
    pub max: Option<i64>,
    pub cid: i64,
}

/// Route information (routez)
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Routez {
    pub server_id: String,
    pub now: String,
    pub num_routes: i64,
    pub routes: Option<Vec<RouteInfo>>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct RouteInfo {
    pub rid: i64,
    pub remote_id: String,
    pub remote_name: Option<String>,
    pub did_solicit: bool,
    pub is_configured: bool,
    pub ip: String,
    pub port: i32,
    pub import: Option<RouteImportExport>,
    pub export: Option<RouteImportExport>,
    pub pending_size: i64,
    pub rtt: Option<String>,
    pub in_msgs: i64,
    pub out_msgs: i64,
    pub in_bytes: i64,
    pub out_bytes: i64,
    pub subscriptions: i32,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct RouteImportExport {
    pub msgs: i64,
    pub bytes: i64,
}

/// Gateway information (gatewayz)
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Gatewayz {
    pub server_id: String,
    pub now: String,
    pub name: Option<String>,
    pub host: Option<String>,
    pub port: Option<i32>,
    pub outbound_gateways: Option<serde_json::Value>,
    pub inbound_gateways: Option<serde_json::Value>,
}

/// Leaf node information (leafz)
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Leafz {
    pub server_id: String,
    pub now: String,
    pub leafnodes: i64,
    pub leafs: Option<Vec<LeafNodeInfo>>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LeafNodeInfo {
    pub name: Option<String>,
    pub is_spoke: bool,
    pub account: String,
    pub ip: String,
    pub port: i32,
    pub rtt: Option<String>,
    pub in_msgs: i64,
    pub out_msgs: i64,
    pub in_bytes: i64,
    pub out_bytes: i64,
    pub subscriptions: i32,
    pub subscriptions_list: Option<Vec<String>>,
}

/// Subscription information (subsz)
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Subsz {
    pub server_id: String,
    pub now: String,
    pub num_subscriptions: i64,
    pub num_cache: i64,
    pub num_inserts: i64,
    pub num_removes: i64,
    pub num_matches: i64,
    pub cache_hit_rate: f64,
    pub max_fanout: i64,
    pub avg_fanout: f64,
}

/// Account information (accountz)
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Accountz {
    pub server_id: String,
    pub now: String,
    pub system_account: Option<String>,
    pub accounts: Option<Vec<String>>,
    pub account_detail: Option<AccountDetail>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct AccountDetail {
    pub account_name: String,
    pub update_time: Option<String>,
    pub is_system: Option<bool>,
    pub expired: Option<bool>,
    pub complete: Option<bool>,
    pub jetstream_enabled: Option<bool>,
    pub leafnode_connections: Option<i64>,
    pub client_connections: Option<i64>,
    pub subscriptions: Option<i64>,
    pub exports: Option<Vec<serde_json::Value>>,
    pub imports: Option<Vec<serde_json::Value>>,
    pub mappings: Option<serde_json::Value>,
}

/// JetStream information (jsz)
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Jsz {
    pub server_id: String,
    pub now: String,
    pub disabled: Option<bool>,
    pub config: Option<JszConfig>,
    pub memory: Option<i64>,
    pub storage: Option<i64>,
    pub reserved_memory: Option<i64>,
    pub reserved_storage: Option<i64>,
    pub accounts: Option<i64>,
    pub ha_assets: Option<i64>,
    pub api: Option<JszApi>,
    pub streams: Option<i64>,
    pub consumers: Option<i64>,
    pub messages: Option<i64>,
    pub bytes: Option<i64>,
    pub meta_cluster: Option<MetaCluster>,
    pub account_details: Option<Vec<AccountJsDetail>>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct JszConfig {
    pub max_memory: i64,
    pub max_storage: i64,
    pub store_dir: String,
    pub domain: Option<String>,
    pub compress_ok: Option<bool>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct JszApi {
    pub total: i64,
    pub errors: i64,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct MetaCluster {
    pub name: Option<String>,
    pub leader: Option<String>,
    pub replicas: Option<Vec<MetaReplica>>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct MetaReplica {
    pub name: String,
    pub current: bool,
    pub offline: Option<bool>,
    pub active: Option<i64>,
    pub lag: Option<i64>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct AccountJsDetail {
    pub name: String,
    pub id: String,
    pub memory: Option<i64>,
    pub storage: Option<i64>,
    pub reserved_memory: Option<i64>,
    pub reserved_storage: Option<i64>,
    pub streams: Option<i64>,
    pub consumers: Option<i64>,
    pub limits: Option<AccountJsLimits>,
    pub stream_detail: Option<Vec<StreamDetail>>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct AccountJsLimits {
    pub max_memory: i64,
    pub max_storage: i64,
    pub max_streams: i64,
    pub max_consumers: i64,
    pub max_ack_pending: Option<i64>,
    pub memory_max_stream_bytes: Option<i64>,
    pub storage_max_stream_bytes: Option<i64>,
    pub max_bytes_required: Option<bool>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct StreamDetail {
    pub name: String,
    pub created: String,
    pub cluster: Option<StreamCluster>,
    pub config: Option<serde_json::Value>,
    pub state: Option<StreamState>,
    pub consumer_detail: Option<Vec<serde_json::Value>>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct StreamCluster {
    pub name: Option<String>,
    pub leader: Option<String>,
    pub replicas: Option<Vec<MetaReplica>>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct StreamState {
    pub messages: i64,
    pub bytes: i64,
    pub first_seq: i64,
    pub first_ts: Option<String>,
    pub last_seq: i64,
    pub last_ts: Option<String>,
    pub consumer_count: i64,
}

/// Health check response
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Health {
    pub status: String,
    #[serde(default)]
    pub error: Option<String>,
}
