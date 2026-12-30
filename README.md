# Pulse

A concurrent TCP server built from scratch in Rust, exploring network programming, protocol design, client connection handling, shared state, multithreading, and graceful shutdown.

## Project Overview

Pulse is a systems-programming project focused on understanding how a TCP server works internally using Rust and its standard library.

The server accepts multiple client connections and handles them concurrently using dedicated worker threads. It implements a small line-based request-response protocol and maintains runtime statistics shared across threads.

The project emphasizes ownership, synchronization, resource management, error handling, and reliable server lifecycle management.

## Features

- TCP listener with configurable host and port
- Concurrent handling of multiple client connections
- Dedicated worker thread for each accepted client connection
- Line-based UTF-8 request-response protocol
- Multiple requests over a single TCP connection
- `PING`, `ECHO`, `TIME`, and `QUIT` commands
- Protocol validation and structured protocol errors
- Client disconnection and TCP half-close handling
- Shared server statistics protected by `Arc<Mutex<ServerState>>`
- Active-client tracking with automatic cleanup when a client worker exits
- Worker thread tracking and completed-worker reaping
- Nonblocking listener loop
- Graceful shutdown through a shutdown channel and an atomic shutdown signal
- Ctrl+C handling for initiating graceful shutdown
- Structured logging using `tracing`
- Unit and integration tests for protocol, state, and shutdown behavior

## Project Structure

```text
pulse/
├── Cargo.toml
├── Cargo.lock
├── config.toml
└── src/
    ├── app.rs
    ├── cli.rs
    ├── config.rs
    ├── error.rs
    ├── logging.rs
    ├── main.rs
    └── server/
        ├── mod.rs
        ├── listener.rs
        ├── protocol.rs
        └── state.rs
```

## Configuration

Pulse uses a TOML configuration file.

Example `config.toml`:

```toml
[logging]
level = "info"

[server]
host = "127.0.0.1"
port = 7916
```

Set `host` and `port` to the interface and port on which the server should listen. A port of `0` can be used in tests to let the operating system select an available port.

## Protocol

Pulse implements a line-based, UTF-8 request-response protocol. Each request and response is terminated by a newline character (`\n`).

### Supported Commands

| Request | Response |
|---|---|
| `PING` | `PONG` |
| `ECHO hello` | `hello` |
| `TIME` | Current UTC server time |
| `QUIT` | `BYE`, then the connection is closed |

Commands are case-sensitive.

### Protocol Errors

| Condition | Response |
|---|---|
| Empty or malformed request | `ERR INVALID_REQUEST` |
| Invalid command arguments | `ERR INVALID_REQUEST` |
| Unknown command | `ERR UNKNOWN_COMMAND` |

Invalid requests do not automatically close the connection. Multiple requests can be sent over the same TCP connection. After receiving `QUIT`, Pulse sends `BYE` and closes that client's connection.

## Concurrency Model

The listener accepts incoming connections. For each accepted connection, Pulse starts a dedicated worker thread to handle that client. This allows the listener to continue accepting other clients while existing clients are being served.

```text
                         Main Application
                                |
                    Start ServerManager
                                |
                         Listener Thread
                                |
                         Accept Connection
                                |
                     Update Shared Server State
                                |
                       Spawn Client Worker
                                |
                 +--------------+--------------+
                 |              |              |
             Worker 1        Worker 2        Worker N
                 |              |              |
           Handle Client   Handle Client   Handle Client
                 |              |              |
           Read/Process/    Read/Process/    Read/Process/
           Write Requests   Write Requests   Write Requests
                 |              |              |
                 +--------------+--------------+
                                |
                       Worker Completion
```

This is a thread-per-connection design, not a fixed-size worker pool. The listener tracks worker threads and reaps completed workers. Shared server statistics are protected by a mutex so multiple threads can update them safely.

## Server State

Pulse maintains runtime statistics through the `ServerState` structure.

| Counter | Description |
|---|---|
| `total_accepted_client` | Total successfully accepted client connections |
| `total_request_processed` | Total requests successfully processed by the server |
| `active_client` | Number of clients currently being handled |

Counter updates use checked arithmetic to detect integer overflow and underflow. Active-client accounting is tied to the client worker's lifecycle so the count is decremented when the worker exits.

## Graceful Shutdown

Pulse supports graceful shutdown initiated by Ctrl+C.

1. The Ctrl+C handler sends a shutdown notification to the main application thread.
2. The main thread asks `ServerManager` to shut down the server.
3. The listener receives the shutdown notification and signals client workers to stop.
4. The listener joins its worker threads before its thread exits.
5. `ServerManager` joins the listener thread and reports shutdown errors.

The listener uses nonblocking accept so it can periodically check for a shutdown notification instead of remaining blocked indefinitely in `accept()`.

## Running Pulse

Start the server:

```bash
cargo run
```

Run the test suite:

```bash
cargo test
```

Check the code:

```bash
cargo check
cargo clippy
```

Connect using Netcat:

```bash
nc 127.0.0.1 7916
```

Example interaction:

```text
PING
PONG

ECHO Hello Pulse
Hello Pulse

TIME
2026-12-07 09:00:00 UTC

QUIT
BYE
```

The displayed time is an example; the server returns the current UTC time.

Press Ctrl+C in the server terminal to initiate graceful shutdown.

## Testing

The project includes tests for protocol parsing and server-state behavior, as well as shutdown lifecycle scenarios.

The shutdown tests cover:

- Normal server shutdown
- Propagation of an error returned by the listener thread
- Handling a panic in the listener thread
- Ctrl+C shutdown with no connected clients
- Ctrl+C shutdown while a client is idle
- Ctrl+C shutdown with multiple connected clients

Run all tests with:

```bash
cargo test
```

## Technologies

- **Language:** Rust (2024 edition)
- **Networking:** `std::net`
- **Threading:** `std::thread`
- **Thread communication:** `std::sync::mpsc`
- **Shared ownership:** `std::sync::Arc`
- **Synchronization:** `std::sync::Mutex` and `std::sync::atomic`
- **Protocol:** Custom line-based text protocol
- **Configuration:** TOML
- **Logging:** `tracing`
- **Ctrl+C handling:** `ctrlc`
- **Testing:** Rust built-in test framework

## What This Project Demonstrates

- TCP connection lifecycle and stream handling
- Designing and parsing a request-response protocol
- Rust ownership and borrowing in concurrent programs
- Sharing state safely between threads
- Synchronization and atomic operations
- Managing worker and listener thread lifecycles
- Graceful shutdown and error propagation
- Testing concurrent server behavior

## Project Status

**Status: Completed**

Pulse is a completed concurrent TCP server project. Its core functionality, server lifecycle, and graceful shutdown behavior have been implemented and tested.