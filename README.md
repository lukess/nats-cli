# NATS CLI

A command-line tool to monitor NATS servers using the official NATS Rust SDK (`async-nats`).

## Features

- **Server Monitoring**: Query NATS server monitoring endpoints (varz, connz, routez, etc.)
- **Multi-Server Support**: Query multiple servers at once
- **JetStream**: View stream messages with flexible filtering
- **Pub/Sub**: Publish and subscribe to messages
- **Request/Reply**: Send requests and receive replies
- **Server Events**: Monitor system events via `$SYS.>` subjects
- **Benchmarking**: Test publish throughput
- **Latency Testing**: Measure round-trip latency
- **Authentication**: Support for user/password, tokens, and credentials files

## Installation

```bash
# Build from source
cargo build --release

# The binary will be at target/release/nats-cli
```

## Usage

### Server Information

```bash
# Show server info (single server)
nats-cli -n myserver.example.com info

# Query multiple servers at once
nats-cli -n server1,server2,server3 info
nats-cli -n server1 -n server2 -n server3 health

# Show detailed server variables
nats-cli varz

# Watch mode (refresh every 2 seconds)
nats-cli varz --watch

# Custom refresh interval
nats-cli varz --watch --interval 5
```

### Connections

```bash
# Show connections
nats-cli connz

# Sort by different fields
nats-cli connz --sort msgs_to --limit 20

# Show subscriptions for each connection
nats-cli connz --subs
```

### Cluster Information

```bash
# Show routes
nats-cli routez

# Show gateways
nats-cli gatewayz

# Show leaf nodes
nats-cli leafz
nats-cli leafz --subs

# List all servers in cluster (requires system account)
nats-cli servers

# Monitor cluster stats (requires system account)
nats-cli cluster
nats-cli cluster --watch
```

### Subscriptions & Accounts

```bash
# Show subscription stats
nats-cli subsz

# Test a subject
nats-cli subsz --test "foo.bar"

# Show accounts
nats-cli accountz
nats-cli accountz --account MY_ACCOUNT
```

### JetStream

```bash
# Show JetStream info
nats-cli jsz

# Include streams
nats-cli jsz --streams

# Include consumers
nats-cli jsz --consumers

# Include configuration
nats-cli jsz --config
```

### Stream View (JetStream Messages)

```bash
# View new messages from a stream
nats-cli streamview MY_STREAM

# View all messages from start
nats-cli streamview MY_STREAM --since all

# View messages from last hour
nats-cli streamview MY_STREAM --since 1h

# View messages from last 30 minutes
nats-cli streamview MY_STREAM --since 30m

# Start from specific sequence number
nats-cli streamview MY_STREAM --since 100

# Filter by subject pattern
nats-cli streamview MY_STREAM -f "orders.>"

# Follow mode (watch for new messages)
nats-cli streamview MY_STREAM --follow

# Limit number of messages
nats-cli streamview MY_STREAM --since all -m 50

# JSON output format
nats-cli streamview MY_STREAM -o json

# Raw output (payload only)
nats-cli streamview MY_STREAM -o raw

# Show message headers
nats-cli streamview MY_STREAM --headers
```

**`--since` options:**

| Value | Description |
|-------|-------------|
| `new` | Only new messages (default) |
| `all` | All messages from beginning |
| `last` | Only the last message |
| `1h`, `30m`, `2d`, `1w` | Messages from duration ago |
| `100` or `seq:100` | Start from sequence number |
| ISO timestamp | Start from specific time |

### Health Check

```bash
# Single server
nats-cli health

# Multiple servers
nats-cli -n server1,server2,server3 health
```

### Pub/Sub Operations

```bash
# Publish a message
nats-cli pub my.subject "Hello, NATS!"

# Subscribe to a subject
nats-cli sub my.subject

# Subscribe with max messages
nats-cli sub "events.>" --max 100

# Request/Reply with timeout
nats-cli request my.service "request payload" --timeout 10
```

### Server Events

```bash
# Listen to all server events (requires system account)
nats-cli events

# Filter events
nats-cli events --filter '$SYS.SERVER.*.STATSZ'
```

### Performance Testing

```bash
# Benchmark publish
nats-cli bench --subject bench.test --messages 100000 --size 256

# Measure latency
nats-cli latency --count 100
```

## Configuration

### Environment Variables

| Variable | Description | Default |
|----------|-------------|---------|
| `NATS_URL` | Base server hostname (auto-derives ports) | `localhost` |
| `NATS_MSG_URL` | Override NATS messaging URL | `nats://<url>:4222` |
| `NATS_MONITOR_URL` | Override HTTP monitoring URL | `http://<url>:8222` |
| `NATS_USER` | Username for authentication | |
| `NATS_PASSWORD` | Password for authentication | |
| `NATS_CREDS` | Path to credentials file | |
| `NATS_TOKEN` | Authentication token | |

### Command-Line Options

```bash
# Set base URL (derives both :4222 and :8222)
nats-cli -n myserver.example.com info

# Override specific URLs
nats-cli -s nats://myserver:4222 pub test "hello"
nats-cli -m http://myserver:8222 varz

# Multiple servers (comma-separated or multiple flags)
nats-cli -n server1,server2,server3 health
nats-cli -n server1 -n server2 -n server3 health

# Authentication
nats-cli -U myuser -P mypassword pub test "hello"
nats-cli -C /path/to/user.creds pub test "hello"
nats-cli --token mytoken pub test "hello"

# Verbose output
nats-cli -v info
```

### Global Options

```
-n, --url <URL>           Base NATS server hostname (can specify multiple)
-s, --server <SERVER>     Override NATS messaging URL (can specify multiple)
-m, --monitor-url <URL>   Override HTTP monitoring URL (can specify multiple)
-U, --user <USER>         Username for authentication
-P, --password <PASS>     Password for authentication
-C, --creds <FILE>        Credentials file (.creds)
    --nkey <NKEY>         NKey seed file or string
    --token <TOKEN>       Authentication token
-v, --verbose             Enable verbose output
```

## Requirements

- Rust 1.70+
- NATS Server with monitoring enabled (`-m 8222` or config)

## NATS Server Configuration

To enable monitoring, start NATS with:

```bash
nats-server -m 8222
```

Or in the configuration file:

```
http_port: 8222
```

For JetStream:

```
jetstream: enabled
```

## License

MIT
