# Pulse

A TCP server built from scratch in Rust, exploring network programming, protocol design, connection handling, server state management, and concurrent systems programming.

## Project Goals

Pulse is a systems-programming project designed to explore how network servers work internally using Rust and its standard library.

The project follows an incremental development approach, starting with a sequential TCP server and gradually evolving into a concurrent server using a worker pool.

## Current Features

- TCP listener and client connection acceptance
- Configurable server host and port
- Line-based TCP communication
- Custom request-response protocol
- Multiple requests over a single TCP connection
- Client disconnection handling
- TCP half-close support
- Protocol error handling
- Server runtime statistics
- Structured logging using `tracing`
- Unit tests for protocol handling and server state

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

## Protocol

Pulse implements a simple line-based, UTF-8 request-response protocol.

Each request and response is terminated by a newline character (`\n`).

### Supported Commands

| Request | Response |
|---|---|
| `PING` | `PONG` |
| `ECHO hello` | `hello` |
| `TIME` | Current UTC server time |
| `QUIT` | `BYE` |

### Protocol Errors

| Condition | Response |
|---|---|
| Empty request | `ERR INVALID_REQUEST` |
| Invalid command arguments | `ERR INVALID_REQUEST` |
| Unknown command | `ERR UNKNOWN_COMMAND` |

Protocol commands are case-sensitive.

Multiple requests can be sent over the same TCP connection.

After receiving `QUIT`, Pulse sends `BYE` and closes that client's connection.

Invalid requests do not automatically close the connection.

## Server State

Pulse maintains runtime statistics through the `ServerState` structure.

Current statistics:

| Counter | Description |
|---|---|
| `total_accepted_client` | Total successfully accepted client connections |
| `total_request_processed` | Total requests successfully processed by the server |
| `active_client` | Number of clients currently being handled |

The counters are updated according to connection and request lifecycle events.

Counter updates use checked arithmetic to prevent integer overflow and underflow.

## Current Architecture

Pulse currently uses a sequential connection-handling architecture.

```text
             TCP Listener
                  |
                  |
             Accept Client
                  |
                  |
           Update Server State
                  |
                  |
             Handle Client
                  |
             +----+----+
             |         |
          Read       Write
          Request    Response
             |         |
             +----+----+
                  |
             Client Ends
                  |
                  |
          Update Server State
                  |
                  |
          Accept Next Client
```

**Current limitation:** The server handles one client at a time. If one client keeps its connection open, other clients must wait until the current client finishes.

This limitation is the main motivation for introducing a worker pool.

## Running Pulse

Start the server using:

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

## Development Roadmap

### Completed

- [x] Mission 1: TCP Foundation
- [x] Mission 2: Protocol Design
- [x] Mission 3: Connection Handling
- [x] Mission 4: Shared Server State

### In Progress

- [ ] Mission 5: Worker Pool and Concurrent Client Handling
  - [ ] Thread fundamentals
  - [ ] Thread communication
  - [ ] Worker pool design
  - [ ] Connection distribution
  - [ ] Shared state across threads
  - [ ] Worker error handling
  - [ ] Concurrency testing

### Planned

- [ ] Mission 6: Configuration and Observability
- [ ] Mission 7: Graceful Shutdown
- [ ] Mission 8: Failure Handling and Resilience
- [ ] Mission 9: Testing and Benchmarking
- [ ] Mission 10: Release v1.0.0

## Technologies

- **Language:** Rust
- **Networking:** `std::net`
- **Threading:** `std::thread` (planned)
- **Communication:** Rust standard library channels (planned)
- **Serialization:** Custom text-based protocol
- **Configuration:** TOML
- **Logging:** `tracing`
- **Testing:** Rust built-in test framework

## Project Philosophy

The main objective is not simply to build a working TCP server.

It is to understand the engineering concepts behind real systems:

- TCP communication
- Network protocol design
- Ownership and borrowing
- Error handling
- Threading and concurrency
- Synchronization
- Resource management
- Server reliability

The project starts with the Rust standard library to understand these foundations before considering asynchronous frameworks such as Tokio.

---

**Project Status:** Mission 4 completed — Mission 5 in progress.
