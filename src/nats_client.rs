use anyhow::{Context, Result};
use async_nats::Client;
use colored::Colorize;
use futures::StreamExt;
use std::time::{Duration, Instant};

/// NATS client wrapper using the official async-nats SDK
pub struct NatsClient {
    client: Client,
}

impl NatsClient {
    /// Connect to a NATS server (no authentication)
    pub async fn connect(server_url: &str) -> Result<Self> {
        let client = async_nats::connect(server_url).await.context(format!(
            "Failed to connect to NATS server at {}",
            server_url
        ))?;

        Ok(Self { client })
    }

    /// Connect to a NATS server with authentication options
    pub async fn connect_with_auth(
        server_url: &str,
        user: Option<&str>,
        password: Option<&str>,
        creds_file: Option<&str>,
        _nkey: Option<&str>,
        token: Option<&str>,
    ) -> Result<Self> {
        let mut options = async_nats::ConnectOptions::new();

        // Apply authentication in order of precedence
        if let Some(creds_path) = creds_file {
            options = options
                .credentials_file(creds_path)
                .await
                .context("Failed to load credentials file")?;
        } else if let Some(tok) = token {
            options = options.token(tok.to_string());
        } else if let (Some(u), Some(p)) = (user, password) {
            options = options.user_and_password(u.to_string(), p.to_string());
        }

        let client = options.connect(server_url).await.context(format!(
            "Failed to connect to NATS server at {}",
            server_url
        ))?;

        Ok(Self { client })
    }

    /// Publish a message to a subject
    pub async fn publish(&self, subject: &str, message: &str) -> Result<()> {
        self.client
            .publish(subject.to_string(), bytes::Bytes::from(message.to_owned()))
            .await
            .context("Failed to publish message")?;

        self.client.flush().await.context("Failed to flush")?;

        Ok(())
    }

    /// Subscribe to a subject and print messages
    pub async fn subscribe(&self, subject: &str, max_messages: usize) -> Result<()> {
        let mut subscriber = self
            .client
            .subscribe(subject.to_string())
            .await
            .context("Failed to subscribe")?;

        let mut count = 0;
        while let Some(message) = subscriber.next().await {
            count += 1;

            let payload = String::from_utf8_lossy(&message.payload);
            let reply = message
                .reply
                .as_ref()
                .map(|r| format!(" (reply: {})", r))
                .unwrap_or_default();

            println!(
                "{} [{}] {}{}: {}",
                "←".green(),
                chrono::Local::now().format("%H:%M:%S%.3f"),
                message.subject.cyan(),
                reply.dimmed(),
                payload
            );

            if max_messages > 0 && count >= max_messages {
                println!("\n{} Received {} messages, stopping.", "✓".green(), count);
                break;
            }
        }

        Ok(())
    }

    /// Send a request and wait for a reply
    pub async fn request(&self, subject: &str, message: &str, timeout: Duration) -> Result<String> {
        let response = tokio::time::timeout(
            timeout,
            self.client
                .request(subject.to_string(), bytes::Bytes::from(message.to_owned())),
        )
        .await
        .context("Request timed out")?
        .context("Failed to send request")?;

        Ok(String::from_utf8_lossy(&response.payload).to_string())
    }

    /// Subscribe to server events ($SYS subjects)
    pub async fn subscribe_events(&self, pattern: &str) -> Result<()> {
        let mut subscriber = self
            .client
            .subscribe(pattern.to_string())
            .await
            .context("Failed to subscribe to events")?;

        println!(
            "{} Connected, waiting for events... (Ctrl+C to stop)\n",
            "✓".green()
        );

        while let Some(message) = subscriber.next().await {
            let payload = String::from_utf8_lossy(&message.payload);

            // Try to pretty-print JSON
            let formatted_payload =
                if let Ok(json) = serde_json::from_str::<serde_json::Value>(&payload) {
                    serde_json::to_string_pretty(&json).unwrap_or_else(|_| payload.to_string())
                } else {
                    payload.to_string()
                };

            println!(
                "{} [{}] {}",
                "→".blue(),
                chrono::Local::now().format("%H:%M:%S%.3f"),
                message.subject.yellow()
            );
            println!("{}\n", formatted_payload);
        }

        Ok(())
    }

    /// Benchmark publish performance
    pub async fn benchmark(
        &self,
        subject: &str,
        num_messages: usize,
        message_size: usize,
    ) -> Result<()> {
        println!(
            "{} Starting benchmark: {} messages of {} bytes to '{}'",
            "→".blue(),
            num_messages,
            message_size,
            subject
        );

        let payload: String = "x".repeat(message_size);
        let payload_bytes = bytes::Bytes::from(payload);

        let start = Instant::now();

        for _ in 0..num_messages {
            self.client
                .publish(subject.to_string(), payload_bytes.clone())
                .await
                .context("Failed to publish")?;
        }

        // Flush to ensure all messages are sent
        self.client.flush().await.context("Failed to flush")?;

        let elapsed = start.elapsed();
        let msgs_per_sec = num_messages as f64 / elapsed.as_secs_f64();
        let mb_per_sec = (num_messages * message_size) as f64 / elapsed.as_secs_f64() / 1_000_000.0;

        println!("\n{} Benchmark Results:", "✓".green());
        println!("  Messages:    {}", num_messages);
        println!("  Message Size: {} bytes", message_size);
        println!("  Total Size:  {} bytes", num_messages * message_size);
        println!("  Duration:    {:?}", elapsed);
        println!("  Throughput:  {:.2} msgs/sec", msgs_per_sec);
        println!("  Bandwidth:   {:.2} MB/sec", mb_per_sec);

        Ok(())
    }

    /// Measure RTT latency
    pub async fn measure_latency(&self, count: usize) -> Result<()> {
        println!("{} Measuring latency with {} pings...", "→".blue(), count);

        let mut latencies = Vec::with_capacity(count);

        for i in 0..count {
            let start = Instant::now();

            // Use NATS flush as a round-trip measurement
            self.client.flush().await.context("Failed to flush")?;

            let elapsed = start.elapsed();
            latencies.push(elapsed);

            if count <= 20 || (i + 1) % (count / 10).max(1) == 0 {
                println!("  Ping {}: {:?}", i + 1, elapsed);
            }
        }

        let total: Duration = latencies.iter().sum();
        let avg = total / count as u32;
        let min = latencies.iter().min().unwrap();
        let max = latencies.iter().max().unwrap();

        // Calculate standard deviation
        let avg_nanos = avg.as_nanos() as f64;
        let variance: f64 = latencies
            .iter()
            .map(|d| {
                let diff = d.as_nanos() as f64 - avg_nanos;
                diff * diff
            })
            .sum::<f64>()
            / count as f64;
        let std_dev = Duration::from_nanos((variance.sqrt()) as u64);

        // Calculate percentiles
        let mut sorted = latencies.clone();
        sorted.sort();
        let p50 = sorted[count / 2];
        let p90 = sorted[(count * 90) / 100];
        let p99 = sorted[(count * 99) / 100];

        println!("\n{} Latency Results:", "✓".green());
        println!("  Count:   {}", count);
        println!("  Min:     {:?}", min);
        println!("  Max:     {:?}", max);
        println!("  Avg:     {:?}", avg);
        println!("  Std Dev: {:?}", std_dev);
        println!("  P50:     {:?}", p50);
        println!("  P90:     {:?}", p90);
        println!("  P99:     {:?}", p99);

        Ok(())
    }

    /// List all servers in the cluster via $SYS.REQ.SERVER.PING
    pub async fn list_servers(&self, timeout: Duration) -> Result<()> {
        use humansize::{format_size, BINARY};
        use serde::Deserialize;

        #[derive(Debug, Deserialize)]
        struct ServerInfo {
            server: ServerDetails,
        }

        #[derive(Debug, Deserialize)]
        struct ServerDetails {
            name: String,
            host: String,
            id: String,
            cluster: Option<String>,
            ver: String,
            seq: Option<u64>,
            jetstream: Option<bool>,
            time: Option<String>,
        }

        println!("{} Discovering servers in cluster...\n", "→".blue());

        // Create inbox for responses
        let inbox = self.client.new_inbox();
        let mut subscriber = self
            .client
            .subscribe(inbox.clone())
            .await
            .context("Failed to subscribe to inbox")?;

        // Send ping request to all servers
        self.client
            .publish_with_reply(
                "$SYS.REQ.SERVER.PING".to_string(),
                inbox,
                bytes::Bytes::new(),
            )
            .await
            .context("Failed to send server ping")?;

        self.client.flush().await?;

        let mut servers = Vec::new();
        let deadline = Instant::now() + timeout;

        // Collect responses until timeout
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                break;
            }

            match tokio::time::timeout(remaining, subscriber.next()).await {
                Ok(Some(msg)) => {
                    if let Ok(info) = serde_json::from_slice::<ServerInfo>(&msg.payload) {
                        servers.push(info.server);
                    }
                }
                _ => break,
            }
        }

        if servers.is_empty() {
            println!(
                "{} No servers responded. Make sure you have access to system account.",
                "⚠".yellow()
            );
            return Ok(());
        }

        println!("{} Found {} servers:\n", "✓".green(), servers.len());

        for server in &servers {
            let js_status = if server.jetstream.unwrap_or(false) {
                "JetStream".green()
            } else {
                "Core".normal()
            };

            println!("{}", server.name.bold());
            println!("  ID:        {}", server.id);
            println!("  Host:      {}", server.host);
            println!("  Version:   {}", server.ver.yellow());
            if let Some(ref cluster) = server.cluster {
                println!("  Cluster:   {}", cluster);
            }
            println!("  Mode:      {}", js_status);
            println!();
        }

        Ok(())
    }

    /// Get detailed info from all servers in the cluster
    pub async fn get_cluster_info(&self, timeout: Duration) -> Result<()> {
        use humansize::{format_size, BINARY};
        use serde::Deserialize;
        use tabled::{settings::Style, Table, Tabled};

        #[derive(Debug, Deserialize)]
        struct StatsResponse {
            server: ServerStats,
        }

        #[derive(Debug, Deserialize)]
        struct ServerStats {
            name: String,
            id: String,
            host: Option<String>,
            ver: Option<String>,
            cluster: Option<String>,
            jetstream: Option<bool>,
            time: Option<String>,
        }

        #[derive(Debug, Deserialize)]
        struct VarzResponse {
            server_id: Option<String>,
            server_name: Option<String>,
            version: Option<String>,
            host: Option<String>,
            port: Option<i32>,
            uptime: Option<String>,
            mem: Option<i64>,
            cpu: Option<f64>,
            connections: Option<i64>,
            total_connections: Option<i64>,
            in_msgs: Option<i64>,
            out_msgs: Option<i64>,
            in_bytes: Option<i64>,
            out_bytes: Option<i64>,
            subscriptions: Option<i64>,
            slow_consumers: Option<i64>,
        }

        println!("{} Querying all servers in cluster...\n", "→".blue());

        // First discover servers
        let inbox = self.client.new_inbox();
        let mut subscriber = self
            .client
            .subscribe(inbox.clone())
            .await
            .context("Failed to subscribe to inbox")?;

        self.client
            .publish_with_reply(
                "$SYS.REQ.SERVER.PING.VARZ".to_string(),
                inbox,
                bytes::Bytes::new(),
            )
            .await
            .context("Failed to send varz request")?;

        self.client.flush().await?;

        let mut results: Vec<VarzResponse> = Vec::new();
        let deadline = Instant::now() + timeout;

        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                break;
            }

            match tokio::time::timeout(remaining, subscriber.next()).await {
                Ok(Some(msg)) => {
                    if let Ok(varz) = serde_json::from_slice::<VarzResponse>(&msg.payload) {
                        results.push(varz);
                    }
                }
                _ => break,
            }
        }

        if results.is_empty() {
            println!(
                "{} No servers responded. Make sure you have access to system account.",
                "⚠".yellow()
            );
            return Ok(());
        }

        println!(
            "{} Cluster Overview ({} servers)\n",
            "✓".green(),
            results.len()
        );

        #[derive(Tabled)]
        struct ServerRow {
            #[tabled(rename = "Name")]
            name: String,
            #[tabled(rename = "Version")]
            version: String,
            #[tabled(rename = "Uptime")]
            uptime: String,
            #[tabled(rename = "CPU %")]
            cpu: String,
            #[tabled(rename = "Memory")]
            mem: String,
            #[tabled(rename = "Conns")]
            conns: String,
            #[tabled(rename = "Subs")]
            subs: String,
            #[tabled(rename = "Msgs In")]
            msgs_in: String,
            #[tabled(rename = "Msgs Out")]
            msgs_out: String,
        }

        let rows: Vec<ServerRow> = results
            .iter()
            .map(|v| ServerRow {
                name: v.server_name.clone().unwrap_or_else(|| "-".to_string()),
                version: v.version.clone().unwrap_or_else(|| "-".to_string()),
                uptime: v.uptime.clone().unwrap_or_else(|| "-".to_string()),
                cpu: format!("{:.1}", v.cpu.unwrap_or(0.0)),
                mem: format_size(v.mem.unwrap_or(0) as u64, BINARY),
                conns: v.connections.unwrap_or(0).to_string(),
                subs: v.subscriptions.unwrap_or(0).to_string(),
                msgs_in: v.in_msgs.unwrap_or(0).to_string(),
                msgs_out: v.out_msgs.unwrap_or(0).to_string(),
            })
            .collect();

        let table = Table::new(rows).with(Style::rounded()).to_string();
        println!("{}", table);

        // Totals
        let total_conns: i64 = results.iter().filter_map(|v| v.connections).sum();
        let total_subs: i64 = results.iter().filter_map(|v| v.subscriptions).sum();
        let total_in: i64 = results.iter().filter_map(|v| v.in_msgs).sum();
        let total_out: i64 = results.iter().filter_map(|v| v.out_msgs).sum();
        let total_in_bytes: i64 = results.iter().filter_map(|v| v.in_bytes).sum();
        let total_out_bytes: i64 = results.iter().filter_map(|v| v.out_bytes).sum();

        println!("\n{}", "Cluster Totals".bold());
        println!("  Connections:   {}", total_conns);
        println!("  Subscriptions: {}", total_subs);
        println!(
            "  Messages In:   {} ({})",
            total_in,
            format_size(total_in_bytes as u64, BINARY)
        );
        println!(
            "  Messages Out:  {} ({})",
            total_out,
            format_size(total_out_bytes as u64, BINARY)
        );

        Ok(())
    }

    /// Watch cluster stats in real-time via $SYS.SERVER.*.STATSZ
    pub async fn watch_cluster_stats(&self) -> Result<()> {
        use humansize::{format_size, BINARY};
        use serde::Deserialize;

        #[derive(Debug, Deserialize)]
        struct StatsMessage {
            server: ServerStatsInfo,
            statsz: StatsInfo,
        }

        #[derive(Debug, Deserialize)]
        struct ServerStatsInfo {
            name: String,
            id: String,
            host: Option<String>,
            cluster: Option<String>,
            ver: Option<String>,
            seq: Option<u64>,
            jetstream: Option<bool>,
            time: Option<String>,
        }

        #[derive(Debug, Deserialize)]
        struct StatsInfo {
            start: Option<String>,
            mem: Option<i64>,
            cores: Option<i32>,
            cpu: Option<f64>,
            connections: Option<i64>,
            total_connections: Option<i64>,
            active_accounts: Option<i64>,
            subscriptions: Option<i64>,
            sent: Option<MsgStats>,
            received: Option<MsgStats>,
            slow_consumers: Option<i64>,
            routes: Option<i64>,
            gateways: Option<i64>,
            leafnodes: Option<i64>,
        }

        #[derive(Debug, Deserialize)]
        struct MsgStats {
            msgs: Option<i64>,
            bytes: Option<i64>,
        }

        println!(
            "{} Watching cluster stats on $SYS.SERVER.*.STATSZ",
            "→".blue()
        );
        println!("{} Press Ctrl+C to stop\n", "ℹ".dimmed());

        let mut subscriber = self
            .client
            .subscribe("$SYS.SERVER.*.STATSZ".to_string())
            .await
            .context("Failed to subscribe to server stats")?;

        while let Some(msg) = subscriber.next().await {
            if let Ok(stats) = serde_json::from_slice::<StatsMessage>(&msg.payload) {
                let server = &stats.server;
                let s = &stats.statsz;

                println!(
                    "[{}] {} {}",
                    chrono::Local::now().format("%H:%M:%S"),
                    server.name.cyan().bold(),
                    server.ver.as_deref().unwrap_or("").dimmed()
                );

                let cpu = s.cpu.unwrap_or(0.0);
                let cpu_str = if cpu > 80.0 {
                    format!("{:.1}%", cpu).red()
                } else if cpu > 50.0 {
                    format!("{:.1}%", cpu).yellow()
                } else {
                    format!("{:.1}%", cpu).green()
                };

                println!(
                    "  CPU: {} | Mem: {} | Conns: {} | Subs: {}",
                    cpu_str,
                    format_size(s.mem.unwrap_or(0) as u64, BINARY),
                    s.connections.unwrap_or(0),
                    s.subscriptions.unwrap_or(0),
                );

                if let (Some(sent), Some(recv)) = (&s.sent, &s.received) {
                    println!(
                        "  In: {} msgs ({}) | Out: {} msgs ({})",
                        recv.msgs.unwrap_or(0),
                        format_size(recv.bytes.unwrap_or(0) as u64, BINARY),
                        sent.msgs.unwrap_or(0),
                        format_size(sent.bytes.unwrap_or(0) as u64, BINARY),
                    );
                }

                if s.slow_consumers.unwrap_or(0) > 0 {
                    println!(
                        "  {} Slow consumers: {}",
                        "⚠".yellow(),
                        s.slow_consumers.unwrap_or(0)
                    );
                }

                println!();
            }
        }

        Ok(())
    }

    /// View messages from a JetStream stream
    pub async fn stream_view(
        &self,
        stream_name: &str,
        since: &str,
        filter_subject: Option<&str>,
        max_messages: usize,
        follow: bool,
        output_format: &str,
        show_headers: bool,
    ) -> Result<()> {
        use async_nats::jetstream::{self, consumer::pull::Config as ConsumerConfig};
        use humansize::{format_size, BINARY};

        println!("{} Connecting to JetStream...", "→".blue());

        let jetstream = jetstream::new(self.client.clone());

        // Get stream info first
        let mut stream = jetstream
            .get_stream(stream_name)
            .await
            .context(format!("Failed to get stream '{}'", stream_name))?;

        let stream_info = stream.info().await.context("Failed to get stream info")?;

        println!(
            "{} Stream '{}': {} messages, {} bytes",
            "✓".green(),
            stream_name,
            stream_info.state.messages,
            format_size(stream_info.state.bytes, BINARY)
        );

        // Parse the --since value to determine start position
        let deliver_policy = Self::parse_since(since, stream_info)?;

        // Create ephemeral consumer configuration
        let consumer_config = if let Some(filter) = filter_subject {
            ConsumerConfig {
                deliver_policy,
                filter_subject: filter.to_string(),
                ..Default::default()
            }
        } else {
            ConsumerConfig {
                deliver_policy,
                ..Default::default()
            }
        };

        // Create ephemeral consumer
        let consumer = stream
            .create_consumer(consumer_config)
            .await
            .context("Failed to create consumer")?;

        println!(
            "{} Starting from {:?}{}",
            "→".blue(),
            since,
            filter_subject
                .map(|f| format!(" (filter: {})", f))
                .unwrap_or_default()
        );

        if follow {
            println!("{} Following stream (Ctrl+C to stop)...\n", "ℹ".dimmed());
        } else if max_messages > 0 {
            println!(
                "{} Showing up to {} messages...\n",
                "ℹ".dimmed(),
                max_messages
            );
        } else {
            println!();
        }

        // Fetch messages
        let mut messages = consumer
            .messages()
            .await
            .context("Failed to start consuming messages")?;

        let mut count = 0;

        while let Some(msg_result) = messages.next().await {
            match msg_result {
                Ok(msg) => {
                    count += 1;

                    Self::print_stream_message(&msg, count, output_format, show_headers);

                    // Acknowledge the message
                    if let Err(e) = msg.ack().await {
                        eprintln!("{} Failed to ack message: {}", "⚠".yellow(), e);
                    }

                    // Check if we've reached max messages
                    if max_messages > 0 && count >= max_messages {
                        println!("\n{} Reached {} messages limit", "✓".green(), max_messages);
                        break;
                    }

                    // If not following and we've caught up, check if there are more messages
                    if !follow {
                        // Small delay to allow batch fetching
                        tokio::time::sleep(Duration::from_millis(10)).await;
                    }
                }
                Err(e) => {
                    eprintln!("{} Error receiving message: {}", "✗".red(), e);
                    break;
                }
            }
        }

        if count == 0 {
            println!("{} No messages found", "ℹ".dimmed());
        } else if !follow && (max_messages == 0 || count < max_messages) {
            println!("\n{} Displayed {} messages", "✓".green(), count);
        }

        Ok(())
    }

    /// Parse the --since argument into a JetStream DeliverPolicy
    fn parse_since(
        since: &str,
        _stream_info: &async_nats::jetstream::stream::Info,
    ) -> Result<async_nats::jetstream::consumer::DeliverPolicy> {
        use async_nats::jetstream::consumer::DeliverPolicy;
        use std::time::SystemTime;

        let since_lower = since.to_lowercase();

        match since_lower.as_str() {
            "all" | "first" | "start" => Ok(DeliverPolicy::All),
            "new" | "latest" => Ok(DeliverPolicy::New),
            "last" => Ok(DeliverPolicy::Last),
            s if s.starts_with("seq:") || s.parse::<u64>().is_ok() => {
                let seq_str = s.strip_prefix("seq:").unwrap_or(s);
                let seq: u64 = seq_str.parse().context("Invalid sequence number")?;
                Ok(DeliverPolicy::ByStartSequence {
                    start_sequence: seq,
                })
            }
            s => {
                // Try to parse as duration (e.g., "1h", "30m", "2d")
                if let Some(duration) = Self::parse_duration(s) {
                    let start_time = SystemTime::now()
                        - std::time::Duration::from_secs(duration.num_seconds() as u64);
                    Ok(DeliverPolicy::ByStartTime {
                        start_time: start_time.into(),
                    })
                } else {
                    // Try to parse as ISO timestamp
                    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(s) {
                        let system_time = SystemTime::UNIX_EPOCH
                            + std::time::Duration::from_secs(dt.timestamp() as u64);
                        Ok(DeliverPolicy::ByStartTime {
                            start_time: system_time.into(),
                        })
                    } else {
                        anyhow::bail!(
                            "Invalid --since value: '{}'. Use: all, new, last, <seq>, <duration> (1h, 30m, 2d), or ISO timestamp",
                            since
                        );
                    }
                }
            }
        }
    }

    /// Parse duration string like "1h", "30m", "2d", "1h30m"
    fn parse_duration(s: &str) -> Option<chrono::Duration> {
        let mut total_seconds: i64 = 0;
        let mut num_str = String::new();

        for c in s.chars() {
            if c.is_ascii_digit() {
                num_str.push(c);
            } else if let Ok(num) = num_str.parse::<i64>() {
                match c {
                    's' => total_seconds += num,
                    'm' => total_seconds += num * 60,
                    'h' => total_seconds += num * 3600,
                    'd' => total_seconds += num * 86400,
                    'w' => total_seconds += num * 604800,
                    _ => return None,
                }
                num_str.clear();
            } else if !num_str.is_empty() {
                return None;
            }
        }

        if total_seconds > 0 {
            Some(chrono::Duration::seconds(total_seconds))
        } else {
            None
        }
    }

    /// Print a stream message in the specified format
    fn print_stream_message(
        msg: &async_nats::jetstream::Message,
        index: usize,
        format: &str,
        show_headers: bool,
    ) {
        let info = msg.info();
        let subject = &msg.subject;
        let payload = &msg.payload;

        match format {
            "json" => {
                let mut obj = serde_json::json!({
                    "index": index,
                    "subject": subject.as_str(),
                    "stream_sequence": info.as_ref().map(|i| i.stream_sequence).ok(),
                    "consumer_sequence": info.as_ref().map(|i| i.consumer_sequence).ok(),
                    "pending": info.as_ref().map(|i| i.pending).ok(),
                    "timestamp": info.as_ref().map(|i| format!("{:?}", i.published)).ok(),
                });

                // Try to parse payload as JSON
                if let Ok(json_payload) = serde_json::from_slice::<serde_json::Value>(payload) {
                    obj["payload"] = json_payload;
                } else {
                    obj["payload"] =
                        serde_json::Value::String(String::from_utf8_lossy(payload).to_string());
                }

                if show_headers {
                    if let Some(headers) = &msg.headers {
                        let headers_map: std::collections::HashMap<String, Vec<String>> = headers
                            .iter()
                            .map(|(k, v)| {
                                (k.to_string(), v.iter().map(|s| s.to_string()).collect())
                            })
                            .collect();
                        obj["headers"] = serde_json::to_value(headers_map).unwrap_or_default();
                    }
                }

                println!("{}", serde_json::to_string(&obj).unwrap_or_default());
            }
            "raw" => {
                println!("{}", String::from_utf8_lossy(payload));
            }
            _ => {
                // Text format (default)
                if let Ok(info) = info {
                    // Convert time::OffsetDateTime to a formatted string
                    let timestamp = format!(
                        "{}-{:02}-{:02} {:02}:{:02}:{:02}.{:03}",
                        info.published.year(),
                        info.published.month() as u8,
                        info.published.day(),
                        info.published.hour(),
                        info.published.minute(),
                        info.published.second(),
                        info.published.millisecond()
                    );

                    println!(
                        "{} [{}] {} (seq: {}, pending: {})",
                        "←".green(),
                        timestamp,
                        subject.cyan(),
                        info.stream_sequence.to_string().yellow(),
                        info.pending,
                    );
                } else {
                    println!("{} [#{}] {}", "←".green(), index, subject.cyan(),);
                }

                if show_headers {
                    if let Some(headers) = &msg.headers {
                        for (key, values) in headers.iter() {
                            for value in values {
                                println!("  {}: {}", key.to_string().dimmed(), value);
                            }
                        }
                    }
                }

                // Try to pretty-print JSON, otherwise show as text
                let payload_str = String::from_utf8_lossy(payload);
                if let Ok(json) = serde_json::from_str::<serde_json::Value>(&payload_str) {
                    if let Ok(pretty) = serde_json::to_string_pretty(&json) {
                        for line in pretty.lines() {
                            println!("  {}", line);
                        }
                    } else {
                        println!("  {}", payload_str);
                    }
                } else {
                    println!("  {}", payload_str);
                }
                println!();
            }
        }
    }
}
