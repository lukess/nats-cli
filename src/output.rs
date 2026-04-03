use colored::Colorize;
use humansize::{format_size, BINARY};
use tabled::{settings::Style, Table, Tabled};

use crate::types::*;

/// Print server basic info
pub fn print_server_info(varz: &Varz) {
    println!("{}", "Server Information".bold().underline());
    println!();
    println!("  Server ID:     {}", varz.server_id.cyan());
    println!("  Server Name:   {}", varz.server_name.green());
    println!("  Version:       {}", varz.version.yellow());
    println!("  Go Version:    {}", varz.go.as_deref().unwrap_or("N/A"));
    println!("  Host:          {}:{}", varz.host, varz.port);
    println!("  Uptime:        {}", varz.uptime.green());
    println!("  CPU Cores:     {}", varz.cores);
    println!("  CPU Usage:     {:.2}%", varz.cpu);
    println!("  Memory:        {}", format_size(varz.mem as u64, BINARY));
    println!();
    println!("{}", "Connections".bold());
    println!("  Current:       {}", varz.connections);
    println!("  Total:         {}", varz.total_connections);
    println!();
    println!("{}", "Messages".bold());
    println!("  In:            {}", varz.in_msgs);
    println!("  Out:           {}", varz.out_msgs);
    println!(
        "  In Bytes:      {}",
        format_size(varz.in_bytes as u64, BINARY)
    );
    println!(
        "  Out Bytes:     {}",
        format_size(varz.out_bytes as u64, BINARY)
    );
    println!();
    println!("{}", "Subscriptions".bold());
    println!("  Count:         {}", varz.subscriptions);
    println!("  Slow Consumers: {}", varz.slow_consumers);
}

/// Print detailed server variables
pub fn print_varz(varz: &Varz) {
    println!("{}", "Server Variables (varz)".bold().underline());
    println!("Time: {}", varz.now);
    println!();

    // System info
    println!("{}", "System".bold());
    println!("  Server ID:       {}", varz.server_id);
    println!("  Server Name:     {}", varz.server_name.green());
    println!("  Version:         {}", varz.version.yellow());
    if let Some(ref commit) = varz.git_commit {
        println!("  Git Commit:      {}", commit);
    }
    if let Some(ref go) = varz.go {
        println!("  Go Version:      {}", go);
    }
    println!("  Host:            {}:{}", varz.host, varz.port);
    println!("  Uptime:          {}", varz.uptime.green());
    println!();

    // Resources
    println!("{}", "Resources".bold());
    println!("  CPU Cores:       {}", varz.cores);
    if let Some(gomaxprocs) = varz.gomaxprocs {
        println!("  GOMAXPROCS:      {}", gomaxprocs);
    }
    println!("  CPU Usage:       {:.2}%", varz.cpu);
    println!(
        "  Memory:          {}",
        format_size(varz.mem as u64, BINARY)
    );
    println!();

    // Limits
    println!("{}", "Limits".bold());
    if let Some(max_conn) = varz.max_connections {
        println!("  Max Connections: {}", max_conn);
    }
    println!(
        "  Max Payload:     {}",
        format_size(varz.max_payload as u64, BINARY)
    );
    if let Some(max_pending) = varz.max_pending {
        println!(
            "  Max Pending:     {}",
            format_size(max_pending as u64, BINARY)
        );
    }
    if let Some(max_subs) = varz.max_subscriptions {
        println!("  Max Subs:        {}", max_subs);
    }
    println!();

    // Stats
    println!("{}", "Statistics".bold());
    println!(
        "  Connections:     {} (total: {})",
        varz.connections, varz.total_connections
    );
    if let Some(routes) = varz.routes {
        println!("  Routes:          {}", routes);
    }
    if let Some(leafnodes) = varz.leafnodes {
        println!("  Leaf Nodes:      {}", leafnodes);
    }
    println!("  Subscriptions:   {}", varz.subscriptions);
    println!("  Slow Consumers:  {}", varz.slow_consumers);
    println!();

    // Messages
    println!("{}", "Messages".bold());
    println!(
        "  In:              {} ({}/s avg)",
        varz.in_msgs,
        calculate_rate(varz.in_msgs, &varz.uptime)
    );
    println!(
        "  Out:             {} ({}/s avg)",
        varz.out_msgs,
        calculate_rate(varz.out_msgs, &varz.uptime)
    );
    println!(
        "  In Bytes:        {}",
        format_size(varz.in_bytes as u64, BINARY)
    );
    println!(
        "  Out Bytes:       {}",
        format_size(varz.out_bytes as u64, BINARY)
    );

    // JetStream
    if let Some(ref js) = varz.jetstream {
        println!();
        println!("{}", "JetStream".bold());
        if let Some(max_mem) = js.max_memory {
            println!("  Max Memory:      {}", format_size(max_mem as u64, BINARY));
        }
        if let Some(max_store) = js.max_storage {
            println!(
                "  Max Storage:     {}",
                format_size(max_store as u64, BINARY)
            );
        }
        if let Some(ref store_dir) = js.store_dir {
            println!("  Store Dir:       {}", store_dir);
        }
        if let Some(ref domain) = js.domain {
            println!("  Domain:          {}", domain);
        }
    }

    // Cluster
    if let Some(ref cluster) = varz.cluster {
        if let Some(ref name) = cluster.name {
            println!();
            println!("{}", "Cluster".bold());
            println!("  Name:            {}", name);
            if let Some(ref host) = cluster.host {
                println!("  Host:            {}", host);
            }
            if let Some(port) = cluster.port {
                println!("  Port:            {}", port);
            }
        }
    }
}

/// Print connection information
pub fn print_connz(connz: &Connz) {
    println!("{}", "Connections (connz)".bold().underline());
    println!("Time: {}", connz.now);
    println!();
    println!(
        "Total Connections: {} (showing {} of {})",
        connz.num_connections,
        connz.connections.as_ref().map(|c| c.len()).unwrap_or(0),
        connz.total
    );
    println!();

    if let Some(ref connections) = connz.connections {
        if connections.is_empty() {
            println!("No active connections.");
            return;
        }

        #[derive(Tabled)]
        struct ConnRow {
            #[tabled(rename = "CID")]
            cid: String,
            #[tabled(rename = "Name")]
            name: String,
            #[tabled(rename = "IP:Port")]
            addr: String,
            #[tabled(rename = "Uptime")]
            uptime: String,
            #[tabled(rename = "Idle")]
            idle: String,
            #[tabled(rename = "Subs")]
            subs: String,
            #[tabled(rename = "Msgs In")]
            msgs_in: String,
            #[tabled(rename = "Msgs Out")]
            msgs_out: String,
            #[tabled(rename = "Bytes In")]
            bytes_in: String,
            #[tabled(rename = "Bytes Out")]
            bytes_out: String,
            #[tabled(rename = "Lang")]
            lang: String,
        }

        let rows: Vec<ConnRow> = connections
            .iter()
            .map(|c| ConnRow {
                cid: c.cid.to_string(),
                name: c.name.clone().unwrap_or_else(|| "-".to_string()),
                addr: format!("{}:{}", c.ip, c.port),
                uptime: c.uptime.clone(),
                idle: c.idle.clone(),
                subs: c.subscriptions.to_string(),
                msgs_in: c.in_msgs.to_string(),
                msgs_out: c.out_msgs.to_string(),
                bytes_in: format_size(c.in_bytes as u64, BINARY),
                bytes_out: format_size(c.out_bytes as u64, BINARY),
                lang: c.lang.clone().unwrap_or_else(|| "-".to_string()),
            })
            .collect();

        let table = Table::new(rows).with(Style::rounded()).to_string();
        println!("{}", table);

        // Print subscription details if available
        for conn in connections {
            if let Some(ref subs) = conn.subscriptions_list {
                if !subs.is_empty() {
                    println!("\n  CID {} subscriptions:", conn.cid);
                    for sub in subs {
                        println!("    - {}", sub);
                    }
                }
            }
        }
    }
}

/// Print route information
pub fn print_routez(routez: &Routez) {
    println!("{}", "Routes (routez)".bold().underline());
    println!("Time: {}", routez.now);
    println!();
    println!("Number of Routes: {}", routez.num_routes);
    println!();

    if let Some(ref routes) = routez.routes {
        if routes.is_empty() {
            println!("No active routes.");
            return;
        }

        for route in routes {
            println!(
                "{}",
                format!("Route {} ({})", route.rid, route.remote_id).bold()
            );
            if let Some(ref name) = route.remote_name {
                println!("  Remote Name:   {}", name);
            }
            println!("  Address:       {}:{}", route.ip, route.port);
            println!("  Did Solicit:   {}", route.did_solicit);
            println!("  Configured:    {}", route.is_configured);
            if let Some(ref rtt) = route.rtt {
                println!("  RTT:           {}", rtt);
            }
            println!("  Subscriptions: {}", route.subscriptions);
            println!(
                "  Messages In:   {} ({} bytes)",
                route.in_msgs,
                format_size(route.in_bytes as u64, BINARY)
            );
            println!(
                "  Messages Out:  {} ({} bytes)",
                route.out_msgs,
                format_size(route.out_bytes as u64, BINARY)
            );
            println!(
                "  Pending:       {}",
                format_size(route.pending_size as u64, BINARY)
            );
            println!();
        }
    }
}

/// Print gateway information
pub fn print_gatewayz(gatewayz: &Gatewayz) {
    println!("{}", "Gateways (gatewayz)".bold().underline());
    println!("Time: {}", gatewayz.now);
    println!();

    if let Some(ref name) = gatewayz.name {
        println!("Gateway Name: {}", name.green());
    }
    if let Some(ref host) = gatewayz.host {
        if let Some(port) = gatewayz.port {
            println!("Gateway Address: {}:{}", host, port);
        }
    }
    println!();

    if let Some(ref outbound) = gatewayz.outbound_gateways {
        println!("{}", "Outbound Gateways:".bold());
        println!(
            "{}",
            serde_json::to_string_pretty(outbound).unwrap_or_else(|_| "N/A".to_string())
        );
    }

    if let Some(ref inbound) = gatewayz.inbound_gateways {
        println!("\n{}", "Inbound Gateways:".bold());
        println!(
            "{}",
            serde_json::to_string_pretty(inbound).unwrap_or_else(|_| "N/A".to_string())
        );
    }
}

/// Print leaf node information
pub fn print_leafz(leafz: &Leafz) {
    println!("{}", "Leaf Nodes (leafz)".bold().underline());
    println!("Time: {}", leafz.now);
    println!();
    println!("Number of Leaf Nodes: {}", leafz.leafnodes);
    println!();

    if let Some(ref leafs) = leafz.leafs {
        if leafs.is_empty() {
            println!("No leaf node connections.");
            return;
        }

        for leaf in leafs {
            let name = leaf.name.as_deref().unwrap_or("unnamed");
            let spoke_status = if leaf.is_spoke { " (spoke)" } else { " (hub)" };
            println!("{}", format!("Leaf: {}{}", name, spoke_status).bold());
            println!("  Account:       {}", leaf.account);
            println!("  Address:       {}:{}", leaf.ip, leaf.port);
            if let Some(ref rtt) = leaf.rtt {
                println!("  RTT:           {}", rtt);
            }
            println!("  Subscriptions: {}", leaf.subscriptions);
            println!(
                "  Messages In:   {} ({} bytes)",
                leaf.in_msgs,
                format_size(leaf.in_bytes as u64, BINARY)
            );
            println!(
                "  Messages Out:  {} ({} bytes)",
                leaf.out_msgs,
                format_size(leaf.out_bytes as u64, BINARY)
            );

            if let Some(ref subs) = leaf.subscriptions_list {
                if !subs.is_empty() {
                    println!("  Subscription List:");
                    for sub in subs.iter().take(20) {
                        println!("    - {}", sub);
                    }
                    if subs.len() > 20 {
                        println!("    ... and {} more", subs.len() - 20);
                    }
                }
            }
            println!();
        }
    }
}

/// Print subscription information
pub fn print_subsz(subsz: &Subsz) {
    println!("{}", "Subscriptions (subsz)".bold().underline());
    println!("Time: {}", subsz.now);
    println!();
    println!("Total Subscriptions: {}", subsz.num_subscriptions);
    println!("Cache Size:          {}", subsz.num_cache);
    println!("Cache Hit Rate:      {:.2}%", subsz.cache_hit_rate);
    println!();
    println!("{}", "Operations".bold());
    println!("  Inserts:         {}", subsz.num_inserts);
    println!("  Removes:         {}", subsz.num_removes);
    println!("  Matches:         {}", subsz.num_matches);
    println!();
    println!("{}", "Fanout".bold());
    println!("  Max:             {}", subsz.max_fanout);
    println!("  Average:         {:.2}", subsz.avg_fanout);
}

/// Print account information
pub fn print_accountz(accountz: &Accountz) {
    println!("{}", "Accounts (accountz)".bold().underline());
    println!("Time: {}", accountz.now);
    println!();

    if let Some(ref system) = accountz.system_account {
        println!("System Account: {}", system.green());
    }

    if let Some(ref accounts) = accountz.accounts {
        println!("\nAccounts ({}):", accounts.len());
        for acc in accounts {
            println!("  - {}", acc);
        }
    }

    if let Some(ref detail) = accountz.account_detail {
        println!("\n{}", "Account Detail".bold());
        println!("  Name:          {}", detail.account_name);
        if let Some(ref update_time) = detail.update_time {
            println!("  Updated:       {}", update_time);
        }
        if let Some(is_sys) = detail.is_system {
            println!("  System:        {}", is_sys);
        }
        if let Some(js) = detail.jetstream_enabled {
            println!(
                "  JetStream:     {}",
                if js { "enabled" } else { "disabled" }
            );
        }
        if let Some(clients) = detail.client_connections {
            println!("  Clients:       {}", clients);
        }
        if let Some(leafs) = detail.leafnode_connections {
            println!("  Leaf Nodes:    {}", leafs);
        }
        if let Some(subs) = detail.subscriptions {
            println!("  Subscriptions: {}", subs);
        }
    }
}

/// Print JetStream information
pub fn print_jsz(jsz: &Jsz) {
    println!("{}", "JetStream (jsz)".bold().underline());
    println!("Time: {}", jsz.now);
    println!();

    if jsz.disabled.unwrap_or(false) {
        println!("{}", "JetStream is DISABLED".red());
        return;
    }

    // Config
    if let Some(ref config) = jsz.config {
        println!("{}", "Configuration".bold());
        println!(
            "  Max Memory:    {}",
            format_size(config.max_memory as u64, BINARY)
        );
        println!(
            "  Max Storage:   {}",
            format_size(config.max_storage as u64, BINARY)
        );
        println!("  Store Dir:     {}", config.store_dir);
        if let Some(ref domain) = config.domain {
            println!("  Domain:        {}", domain);
        }
        println!();
    }

    // Usage
    println!("{}", "Usage".bold());
    if let Some(mem) = jsz.memory {
        println!("  Memory Used:   {}", format_size(mem as u64, BINARY));
    }
    if let Some(storage) = jsz.storage {
        println!("  Storage Used:  {}", format_size(storage as u64, BINARY));
    }
    if let Some(reserved_mem) = jsz.reserved_memory {
        println!(
            "  Reserved Mem:  {}",
            format_size(reserved_mem as u64, BINARY)
        );
    }
    if let Some(reserved_store) = jsz.reserved_storage {
        println!(
            "  Reserved Store:{}",
            format_size(reserved_store as u64, BINARY)
        );
    }
    println!();

    // Statistics
    println!("{}", "Statistics".bold());
    if let Some(accounts) = jsz.accounts {
        println!("  Accounts:      {}", accounts);
    }
    if let Some(streams) = jsz.streams {
        println!("  Streams:       {}", streams);
    }
    if let Some(consumers) = jsz.consumers {
        println!("  Consumers:     {}", consumers);
    }
    if let Some(messages) = jsz.messages {
        println!("  Messages:      {}", messages);
    }
    if let Some(bytes) = jsz.bytes {
        println!("  Total Bytes:   {}", format_size(bytes as u64, BINARY));
    }
    if let Some(ha) = jsz.ha_assets {
        println!("  HA Assets:     {}", ha);
    }

    // API stats
    if let Some(ref api) = jsz.api {
        println!();
        println!("{}", "API".bold());
        println!("  Total Calls:   {}", api.total);
        println!("  Errors:        {}", api.errors);
    }

    // Meta cluster
    if let Some(ref meta) = jsz.meta_cluster {
        println!();
        println!("{}", "Meta Cluster".bold());
        if let Some(ref name) = meta.name {
            println!("  Name:          {}", name);
        }
        if let Some(ref leader) = meta.leader {
            println!("  Leader:        {}", leader.green());
        }
        if let Some(ref replicas) = meta.replicas {
            println!("  Replicas:");
            for replica in replicas {
                let status = if replica.current {
                    "current".green()
                } else if replica.offline.unwrap_or(false) {
                    "offline".red()
                } else {
                    "syncing".yellow()
                };
                println!("    - {} ({})", replica.name, status);
            }
        }
    }

    // Account details with streams
    if let Some(ref accounts) = jsz.account_details {
        for account in accounts {
            println!();
            println!(
                "{}",
                format!("Account: {} ({})", account.name, account.id).bold()
            );
            if let Some(mem) = account.memory {
                println!("  Memory:        {}", format_size(mem as u64, BINARY));
            }
            if let Some(storage) = account.storage {
                println!("  Storage:       {}", format_size(storage as u64, BINARY));
            }
            if let Some(streams) = account.streams {
                println!("  Streams:       {}", streams);
            }
            if let Some(consumers) = account.consumers {
                println!("  Consumers:     {}", consumers);
            }

            if let Some(ref stream_details) = account.stream_detail {
                for stream in stream_details {
                    println!();
                    println!("    {}", format!("Stream: {}", stream.name).cyan());
                    println!("      Created:   {}", stream.created);
                    if let Some(ref state) = stream.state {
                        println!("      Messages:  {}", state.messages);
                        println!(
                            "      Bytes:     {}",
                            format_size(state.bytes as u64, BINARY)
                        );
                        println!("      Consumers: {}", state.consumer_count);
                        println!("      First Seq: {}", state.first_seq);
                        println!("      Last Seq:  {}", state.last_seq);
                    }
                }
            }
        }
    }
}

/// Print health check result
pub fn print_health(health: &Health) {
    if health.status == "ok" {
        println!("{} Server is healthy", "✓".green().bold());
    } else {
        println!("{} Server is unhealthy", "✗".red().bold());
        println!("  Status: {}", health.status);
        if let Some(ref error) = health.error {
            println!("  Error: {}", error.red());
        }
    }
}

/// Calculate approximate message rate from uptime string
fn calculate_rate(msgs: i64, uptime: &str) -> String {
    // Parse uptime string (e.g., "1h30m45s")
    let mut total_seconds = 0u64;

    let parts: Vec<&str> = uptime.split(|c: char| c.is_alphabetic()).collect();
    let units: Vec<char> = uptime.chars().filter(|c| c.is_alphabetic()).collect();

    for (i, part) in parts.iter().enumerate() {
        if part.is_empty() {
            continue;
        }
        if let Ok(num) = part.parse::<u64>() {
            if i < units.len() {
                match units[i] {
                    'd' => total_seconds += num * 86400,
                    'h' => total_seconds += num * 3600,
                    'm' => total_seconds += num * 60,
                    's' => total_seconds += num,
                    _ => {}
                }
            }
        }
    }

    if total_seconds == 0 {
        return "N/A".to_string();
    }

    let rate = msgs as f64 / total_seconds as f64;
    if rate < 1.0 {
        format!("{:.2}", rate)
    } else if rate < 1000.0 {
        format!("{:.0}", rate)
    } else if rate < 1_000_000.0 {
        format!("{:.1}K", rate / 1000.0)
    } else {
        format!("{:.1}M", rate / 1_000_000.0)
    }
}
