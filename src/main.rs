use anyhow::Result;
use clap::{Parser, Subcommand};
use colored::Colorize;
use std::time::Duration;
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

mod monitor;
mod nats_client;
mod output;
mod types;

use monitor::Monitor;
use nats_client::NatsClient;

/// NATS CLI - A command-line tool to monitor NATS servers
#[derive(Parser)]
#[command(name = "nats-cli")]
#[command(author, version, about, long_about = None)]
struct Cli {
    /// Base NATS server hostname or URL (can be specified multiple times)
    /// Used to derive messaging (:4222) and monitoring (:8222) URLs
    #[arg(
        short = 'n',
        long,
        default_value = "localhost",
        env = "NATS_URL",
        value_delimiter = ','
    )]
    url: Vec<String>,

    /// Override NATS messaging URL (can be specified multiple times)
    #[arg(short, long, env = "NATS_MSG_URL", value_delimiter = ',')]
    server: Vec<String>,

    /// Override NATS monitoring HTTP endpoint (can be specified multiple times)
    #[arg(short, long, env = "NATS_MONITOR_URL", value_delimiter = ',')]
    monitor_url: Vec<String>,

    /// User for authentication
    #[arg(short = 'U', long, env = "NATS_USER")]
    user: Option<String>,

    /// Password for authentication
    #[arg(short = 'P', long, env = "NATS_PASSWORD")]
    password: Option<String>,

    /// NKey seed file or seed string for authentication
    #[arg(long, env = "NATS_NKEY")]
    nkey: Option<String>,

    /// Credentials file (.creds) for authentication
    #[arg(short = 'C', long, env = "NATS_CREDS")]
    creds: Option<String>,

    /// Authentication token
    #[arg(long, env = "NATS_TOKEN")]
    token: Option<String>,

    /// Enable verbose output
    #[arg(short, long)]
    verbose: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Show general server information
    Info,

    /// Show server variables (varz)
    Varz {
        /// Watch mode - continuously refresh
        #[arg(short, long)]
        watch: bool,

        /// Refresh interval in seconds (for watch mode)
        #[arg(short, long, default_value = "2")]
        interval: u64,
    },

    /// Show connection information (connz)
    Connz {
        /// Sort by: cid, start, subs, pending, msgs_to, msgs_from, bytes_to, bytes_from, last, idle
        #[arg(short, long, default_value = "cid")]
        sort: String,

        /// Number of connections to show
        #[arg(short, long, default_value = "10")]
        limit: usize,

        /// Show subscriptions for each connection
        #[arg(long)]
        subs: bool,
    },

    /// Show route information (routez)
    Routez,

    /// Show gateway information (gatewayz)
    Gatewayz,

    /// Show leaf node information (leafz)
    Leafz {
        /// Show subscriptions
        #[arg(long)]
        subs: bool,
    },

    /// Show subscription information (subsz)
    Subsz {
        /// Number of subscriptions to show
        #[arg(short, long, default_value = "10")]
        limit: usize,

        /// Test a subject for matching subscriptions
        #[arg(short, long)]
        test: Option<String>,
    },

    /// Show account information (accountz)
    Accountz {
        /// Show specific account
        #[arg(short, long)]
        account: Option<String>,
    },

    /// Show JetStream information (jsz)
    Jsz {
        /// Show streams
        #[arg(long)]
        streams: bool,

        /// Show consumers
        #[arg(long)]
        consumers: bool,

        /// Show configuration
        #[arg(long)]
        config: bool,
    },

    /// Show server health status
    Health,

    /// Publish a message to a subject
    Pub {
        /// Subject to publish to
        subject: String,

        /// Message payload
        message: String,
    },

    /// Subscribe to a subject
    Sub {
        /// Subject to subscribe to
        subject: String,

        /// Maximum number of messages to receive (0 = unlimited)
        #[arg(short, long, default_value = "0")]
        max: usize,
    },

    /// Request-reply to a subject
    Request {
        /// Subject to send request to
        subject: String,

        /// Request payload
        message: String,

        /// Timeout in seconds
        #[arg(short, long, default_value = "5")]
        timeout: u64,
    },

    /// Show server events (subscribe to $SYS.>)
    Events {
        /// Filter events by pattern
        #[arg(short, long)]
        filter: Option<String>,
    },

    /// Benchmark publish performance
    Bench {
        /// Subject to publish to
        #[arg(short, long, default_value = "bench.test")]
        subject: String,

        /// Number of messages to publish
        #[arg(short, long, default_value = "10000")]
        messages: usize,

        /// Message size in bytes
        #[arg(long, default_value = "128")]
        size: usize,
    },

    /// Check server latency
    Latency {
        /// Number of pings
        #[arg(short, long, default_value = "10")]
        count: usize,
    },

    /// Monitor all servers in the cluster via $SYS subjects (single connection)
    Cluster {
        /// Watch mode - continuously refresh stats
        #[arg(short, long)]
        watch: bool,

        /// Timeout in seconds for server responses
        #[arg(short, long, default_value = "2")]
        timeout: u64,
    },

    /// List all servers in the cluster
    Servers {
        /// Timeout in seconds for server responses
        #[arg(short, long, default_value = "2")]
        timeout: u64,
    },

    /// View messages from a JetStream stream
    Streamview {
        /// Stream name
        stream: String,

        /// Start position: "all", "last", "new", "1h", "30m", "2d", or sequence number
        #[arg(long, default_value = "new")]
        since: String,

        /// Filter by subject pattern (optional)
        #[arg(short = 'f', long)]
        filter: Option<String>,

        /// Maximum number of messages to display (0 = unlimited)
        #[arg(short, long, default_value = "0")]
        max: usize,

        /// Follow mode - continue watching for new messages
        #[arg(long)]
        follow: bool,

        /// Output format: text, json, raw
        #[arg(short, long, default_value = "text")]
        output: String,

        /// Show message headers
        #[arg(long)]
        headers: bool,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    // Derive URLs from base URLs
    let server_urls: Vec<String> = if !cli.server.is_empty() {
        cli.server.clone()
    } else {
        cli.url
            .iter()
            .map(|u| {
                let host = u
                    .trim_start_matches("nats://")
                    .trim_start_matches("http://")
                    .trim_start_matches("https://")
                    .split(':')
                    .next()
                    .unwrap_or("localhost");
                format!("nats://{}:4222", host)
            })
            .collect()
    };

    let monitor_urls: Vec<String> = if !cli.monitor_url.is_empty() {
        cli.monitor_url.clone()
    } else {
        cli.url
            .iter()
            .map(|u| {
                let host = u
                    .trim_start_matches("nats://")
                    .trim_start_matches("http://")
                    .trim_start_matches("https://")
                    .split(':')
                    .next()
                    .unwrap_or("localhost");
                format!("http://{}:8222", host)
            })
            .collect()
    };

    // Use first server URL for NATS client operations
    let server_url = server_urls
        .first()
        .cloned()
        .unwrap_or_else(|| "nats://localhost:4222".to_string());

    // Initialize logging
    let filter = if cli.verbose {
        EnvFilter::new("debug")
    } else {
        EnvFilter::new("info")
    };

    tracing_subscriber::registry()
        .with(fmt::layer())
        .with(filter)
        .init();

    match cli.command {
        Commands::Info => {
            for url in &monitor_urls {
                let monitor = Monitor::new(url);
                match monitor.get_varz().await {
                    Ok(info) => {
                        if monitor_urls.len() > 1 {
                            println!("{}", format!("=== {} ===", url).cyan().bold());
                        }
                        output::print_server_info(&info);
                        if monitor_urls.len() > 1 {
                            println!();
                        }
                    }
                    Err(e) => {
                        println!("{} {}: {}", "✗".red(), url, e);
                    }
                }
            }
        }

        Commands::Varz { watch, interval } => {
            if watch {
                loop {
                    print!("\x1B[2J\x1B[1;1H");
                    for url in &monitor_urls {
                        let monitor = Monitor::new(url);
                        if let Ok(varz) = monitor.get_varz().await {
                            if monitor_urls.len() > 1 {
                                println!(
                                    "{}",
                                    format!("=== {} ===", varz.server_name).cyan().bold()
                                );
                            }
                            output::print_varz(&varz);
                            println!();
                        }
                    }
                    tokio::time::sleep(Duration::from_secs(interval)).await;
                }
            } else {
                for url in &monitor_urls {
                    let monitor = Monitor::new(url);
                    match monitor.get_varz().await {
                        Ok(varz) => {
                            if monitor_urls.len() > 1 {
                                println!(
                                    "{}",
                                    format!("=== {} ===", varz.server_name).cyan().bold()
                                );
                            }
                            output::print_varz(&varz);
                            if monitor_urls.len() > 1 {
                                println!();
                            }
                        }
                        Err(e) => {
                            println!("{} {}: {}", "✗".red(), url, e);
                        }
                    }
                }
            }
        }

        Commands::Connz { sort, limit, subs } => {
            for url in &monitor_urls {
                let monitor = Monitor::new(url);
                match monitor.get_connz(&sort, limit, subs).await {
                    Ok(connz) => {
                        if monitor_urls.len() > 1 {
                            println!("{}", format!("=== {} ===", url).cyan().bold());
                        }
                        output::print_connz(&connz);
                        if monitor_urls.len() > 1 {
                            println!();
                        }
                    }
                    Err(e) => {
                        println!("{} {}: {}", "✗".red(), url, e);
                    }
                }
            }
        }

        Commands::Routez => {
            for url in &monitor_urls {
                let monitor = Monitor::new(url);
                match monitor.get_routez().await {
                    Ok(routez) => {
                        if monitor_urls.len() > 1 {
                            println!("{}", format!("=== {} ===", url).cyan().bold());
                        }
                        output::print_routez(&routez);
                        if monitor_urls.len() > 1 {
                            println!();
                        }
                    }
                    Err(e) => {
                        println!("{} {}: {}", "✗".red(), url, e);
                    }
                }
            }
        }

        Commands::Gatewayz => {
            for url in &monitor_urls {
                let monitor = Monitor::new(url);
                match monitor.get_gatewayz().await {
                    Ok(gatewayz) => {
                        if monitor_urls.len() > 1 {
                            println!("{}", format!("=== {} ===", url).cyan().bold());
                        }
                        output::print_gatewayz(&gatewayz);
                        if monitor_urls.len() > 1 {
                            println!();
                        }
                    }
                    Err(e) => {
                        println!("{} {}: {}", "✗".red(), url, e);
                    }
                }
            }
        }

        Commands::Leafz { subs } => {
            for url in &monitor_urls {
                let monitor = Monitor::new(url);
                match monitor.get_leafz(subs).await {
                    Ok(leafz) => {
                        if monitor_urls.len() > 1 {
                            println!("{}", format!("=== {} ===", url).cyan().bold());
                        }
                        output::print_leafz(&leafz);
                        if monitor_urls.len() > 1 {
                            println!();
                        }
                    }
                    Err(e) => {
                        println!("{} {}: {}", "✗".red(), url, e);
                    }
                }
            }
        }

        Commands::Subsz { limit, test } => {
            for url in &monitor_urls {
                let monitor = Monitor::new(url);
                match monitor.get_subsz(limit, test.as_deref()).await {
                    Ok(subsz) => {
                        if monitor_urls.len() > 1 {
                            println!("{}", format!("=== {} ===", url).cyan().bold());
                        }
                        output::print_subsz(&subsz);
                        if monitor_urls.len() > 1 {
                            println!();
                        }
                    }
                    Err(e) => {
                        println!("{} {}: {}", "✗".red(), url, e);
                    }
                }
            }
        }

        Commands::Accountz { account } => {
            for url in &monitor_urls {
                let monitor = Monitor::new(url);
                match monitor.get_accountz(account.as_deref()).await {
                    Ok(accountz) => {
                        if monitor_urls.len() > 1 {
                            println!("{}", format!("=== {} ===", url).cyan().bold());
                        }
                        output::print_accountz(&accountz);
                        if monitor_urls.len() > 1 {
                            println!();
                        }
                    }
                    Err(e) => {
                        println!("{} {}: {}", "✗".red(), url, e);
                    }
                }
            }
        }

        Commands::Jsz {
            streams,
            consumers,
            config,
        } => {
            for url in &monitor_urls {
                let monitor = Monitor::new(url);
                match monitor.get_jsz(streams, consumers, config).await {
                    Ok(jsz) => {
                        if monitor_urls.len() > 1 {
                            println!("{}", format!("=== {} ===", url).cyan().bold());
                        }
                        output::print_jsz(&jsz);
                        if monitor_urls.len() > 1 {
                            println!();
                        }
                    }
                    Err(e) => {
                        println!("{} {}: {}", "✗".red(), url, e);
                    }
                }
            }
        }

        Commands::Health => {
            let mut all_healthy = true;
            for url in &monitor_urls {
                let monitor = Monitor::new(url);
                match monitor.check_health().await {
                    Ok(health) => {
                        if monitor_urls.len() > 1 {
                            print!("{}: ", url);
                        }
                        output::print_health(&health);
                        if health.status != "ok" {
                            all_healthy = false;
                        }
                    }
                    Err(e) => {
                        println!("{} {}: {}", "✗".red(), url, e);
                        all_healthy = false;
                    }
                }
            }
            if !all_healthy {
                std::process::exit(1);
            }
        }

        Commands::Pub { subject, message } => {
            let client = NatsClient::connect_with_auth(
                &server_url,
                cli.user.as_deref(),
                cli.password.as_deref(),
                cli.creds.as_deref(),
                cli.nkey.as_deref(),
                cli.token.as_deref(),
            )
            .await?;
            client.publish(&subject, &message).await?;
            println!("{} Published message to '{}'", "✓".green(), subject);
        }

        Commands::Sub { subject, max } => {
            let client = NatsClient::connect_with_auth(
                &server_url,
                cli.user.as_deref(),
                cli.password.as_deref(),
                cli.creds.as_deref(),
                cli.nkey.as_deref(),
                cli.token.as_deref(),
            )
            .await?;
            println!("{} Subscribing to '{}'...", "→".blue(), subject);
            client.subscribe(&subject, max).await?;
        }

        Commands::Request {
            subject,
            message,
            timeout,
        } => {
            let client = NatsClient::connect_with_auth(
                &server_url,
                cli.user.as_deref(),
                cli.password.as_deref(),
                cli.creds.as_deref(),
                cli.nkey.as_deref(),
                cli.token.as_deref(),
            )
            .await?;
            let response = client
                .request(&subject, &message, Duration::from_secs(timeout))
                .await?;
            println!("{} Response: {}", "←".green(), response);
        }

        Commands::Events { filter } => {
            let client = NatsClient::connect_with_auth(
                &server_url,
                cli.user.as_deref(),
                cli.password.as_deref(),
                cli.creds.as_deref(),
                cli.nkey.as_deref(),
                cli.token.as_deref(),
            )
            .await?;
            let pattern = filter.as_deref().unwrap_or("$SYS.>");
            println!(
                "{} Listening for server events on '{}'...",
                "→".blue(),
                pattern
            );
            client.subscribe_events(pattern).await?;
        }

        Commands::Bench {
            subject,
            messages,
            size,
        } => {
            let client = NatsClient::connect_with_auth(
                &server_url,
                cli.user.as_deref(),
                cli.password.as_deref(),
                cli.creds.as_deref(),
                cli.nkey.as_deref(),
                cli.token.as_deref(),
            )
            .await?;
            client.benchmark(&subject, messages, size).await?;
        }

        Commands::Latency { count } => {
            let client = NatsClient::connect_with_auth(
                &server_url,
                cli.user.as_deref(),
                cli.password.as_deref(),
                cli.creds.as_deref(),
                cli.nkey.as_deref(),
                cli.token.as_deref(),
            )
            .await?;
            client.measure_latency(count).await?;
        }

        Commands::Cluster { watch, timeout } => {
            let client = NatsClient::connect_with_auth(
                &server_url,
                cli.user.as_deref(),
                cli.password.as_deref(),
                cli.creds.as_deref(),
                cli.nkey.as_deref(),
                cli.token.as_deref(),
            )
            .await?;
            if watch {
                client.watch_cluster_stats().await?;
            } else {
                client
                    .get_cluster_info(Duration::from_secs(timeout))
                    .await?;
            }
        }

        Commands::Servers { timeout } => {
            let client = NatsClient::connect_with_auth(
                &server_url,
                cli.user.as_deref(),
                cli.password.as_deref(),
                cli.creds.as_deref(),
                cli.nkey.as_deref(),
                cli.token.as_deref(),
            )
            .await?;
            client.list_servers(Duration::from_secs(timeout)).await?;
        }

        Commands::Streamview {
            stream,
            since,
            filter,
            max,
            follow,
            output,
            headers,
        } => {
            let client = NatsClient::connect_with_auth(
                &server_url,
                cli.user.as_deref(),
                cli.password.as_deref(),
                cli.creds.as_deref(),
                cli.nkey.as_deref(),
                cli.token.as_deref(),
            )
            .await?;
            client
                .stream_view(
                    &stream,
                    &since,
                    filter.as_deref(),
                    max,
                    follow,
                    &output,
                    headers,
                )
                .await?;
        }
    }

    Ok(())
}
