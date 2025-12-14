# Rust gRPC Greeter: A Hands-On Implementation with Tonic

A simple, educational gRPC service implemented in Rust using the [Tonic](https://github.com/hyperium/tonic) crate. This project demonstrates building a unary RPC "Greeter" service where a client sends a name, and the server responds with a personalised greeting. It's structured as a Cargo workspace for easy management of shared protobuf-generated code, server, and client binaries.

Perfect for Rust newcomers to gRPC: type-safe, async-friendly, and performant. Built step-by-step to highlight key concepts like proto definitions, code generation, service implementation, and client-server communication.

## Features

- **Unary RPC**: Client sends `HelloRequest` (with a `name` field); server replies with `HelloReply` (greeting message).
- **Protocol Buffers**: Schema-defined API via `.proto` files for cross-language compatibility.
- **Async Runtime**: Powered by Tokio for non-blocking I/O.
- **Generated Code**: Automatic Rust structs, traits, and stubs via Tonic's build tools.
- **Workspace Setup**: Shared `proto` crate for code reuse between server and client.
- **IPv6 Support**: Listens on `[::1]:5001` for modern networking.

## Prerequisites

- **Rust & Cargo**: Install via [rustup](https://rustup.rs/) (stable channel recommended). Run `rustup default stable` and verify with `rustc --version`.
- **Protocol Buffers Compiler (`protoc`)**: Required for proto codegen.
  - macOS: `brew install protobuf` (includes `protoc`).
  - Ubuntu/Debian: `sudo apt install protobuf-compiler`.
  - Windows: Download from [GitHub releases](https://github.com/protocolbuffers/protobuf/releases).
  - Verify: `protoc --version` (aim for v3.12+).
- **Git**: For cloning and pushing.
- Optional: Docker for containerization (not covered here, but easy to add).

## Quick Start

1. **Clone the Repo**:

   ```bash
   git clone https://github.com/Xlaez/grpc-greeter.git
   cd grpc-greeter
   ```

2. **Build the Project**:

   ```bash
   cargo build
   ```

   - This fetches dependencies, runs the build script to generate Rust code from `proto/src/greeter.proto`, and compiles everything.

3. **Run the Server** (Terminal 1):

   ```bash
   cargo run --bin server
   ```

   - Output: `Greeter server listening on [::1]:5001`
   - Logs incoming requests with client IP.

4. **Run the Client** (Terminal 2):

   ```bash
   cargo run --bin client
   ```

   - Sends "Hello gRPC Server!" to the server.
   - Output: `RESPONSE="Hello Hello gRPC Server!!"` (note the extra `!` from server formatting).
   - Server side: Logs `Got a request from Some(Ipv6Addr([::1], <port>))`.

5. **Stop**: Ctrl+C in each terminal.

## Project Structure

This uses a Cargo workspace for modularity:

```
grpc-greeter/
├── Cargo.toml          # Workspace config (members: proto, server, client)
├── proto/
│   ├── Cargo.toml      # Shared proto crate: deps for tonic/prost/tokio
│   ├── build.rs        # Codegen script: tonic_build compiles .proto to Rust
│   └── src/
│       ├── greeter.proto  # API schema: service, messages
│       ├── lib.rs         # Exports generated module: `pub mod greeter { include!("greeter.rs"); }`
│       └── greeter.rs     # AUTO-GENERATED: Structs (HelloRequest), traits (Greeter), client/server stubs
├── server/
│   ├── Cargo.toml      # Deps: proto, tokio (full)
│   └── src/main.rs     # Implements Greeter trait, starts tonic::Server
└── client/
    ├── Cargo.toml      # Same as server
    └── src/main.rs     # Dials server, calls GreeterClient::say_hello
```

- **proto**: Generates shared code (messages, traits). Rebuilds on `cargo build`.
- **server**: Implements the service logic.
- **client**: Makes RPC calls.

## How It Works

### 1. Define the API (`greeter.proto`)

Protocol Buffers describe the contract:

```proto
syntax = "proto3";

package greeter;

service Greeter {
  rpc SayHello (HelloRequest) returns (HelloReply);
}

message HelloRequest {
  string name = 1;
}

message HelloReply {
  string message = 1;
}
```

- **Service**: `Greeter` with one RPC method.
- **Messages**: Request/response structs (tagged fields for serialization).

### 2. Code Generation

`proto/build.rs` uses `tonic_build`:

```rust
tonic_build::configure()
    .out_dir("src")
    .compile(&["src/greeter.proto"], &["src"])?;
```

- Outputs `greeter.rs`: `#[derive(...)] pub struct HelloRequest {}`, `pub trait Greeter { async fn say_hello(...) }`, `pub struct GreeterClient<...>`.
- `lib.rs` includes it: `pub mod greeter { include!("greeter.rs"); }`.

### 3. Server Implementation (`server/src/main.rs`)

Implements the generated trait:

```rust
#[tonic::async_trait]
impl Greeter for MyGreeter {
    async fn say_hello(&self, request: Request<HelloRequest>) -> Result<Response<HelloReply>, Status> {
        let reply = HelloReply { message: format!("Hello {}!", request.into_inner().name) };
        Ok(Response::new(reply))
    }
}

Server::builder().add_service(GreeterServer::new(MyGreeter::default())).serve(addr).await?;
```

- Handles requests async, serializes via Prost (Tonic's backend).
- Binds to HTTP/2 endpoint.

### 4. Client Invocation (`client/src/main.rs`)

```rust
let mut client = GreeterClient::new(Channel::from_static("http://[::1]:5001").connect().await?);
let response = client.say_hello(Request::new(HelloRequest { name: "World".into() })).await?;
```

- Connects via channel, calls RPC, deserializes response.

gRPC over HTTP/2 ensures efficient, multiplexed calls. Errors propagate as `tonic::Status`.

## Customization

- **Change Greeting**: Edit `format!("Hello {}!", ...)` in server impl; rebuild.
- **Add Fields**: Update `.proto` (e.g., `i32 age = 2;` in `HelloRequest`), rebuild—both sides auto-adapt.
- **Streaming RPC**: Swap to `rpc SayHello(stream HelloRequest) returns (stream HelloReply);` for bidirectional chat.
- **TLS**: Add `.tls_config(...)` to server builder and client channel for secure transport.
- **Tests**: Add `#[cfg(test)]` in proto for `PartialEq`; write integration tests dialing a test server.

## Troubleshooting

| Issue                                       | Cause                     | Fix                                                                            |
| ------------------------------------------- | ------------------------- | ------------------------------------------------------------------------------ |
| `failed to resolve: tonic_build`            | Build dep missing         | Add `tonic-build = "0.14"` under `[build-dependencies]` in `proto/Cargo.toml`. |
| `could not find protoc`                     | Compiler not installed    | Install via brew/apt; set `PROTOC` env if needed.                              |
| `no such file greeter.proto`                | Proto missing             | Create `proto/src/greeter.proto`.                                              |
| `OUT_DIR not set`                           | Macro in wrong crate      | Use `include!` in `lib.rs`; generate to `src/` via `.out_dir("src")`.          |
| `unresolved import greeter_client::Greeter` | Wrong name                | Use `GreeterClient` (client stub); ensure `tonic_build` for full gen.          |
| `connection refused`                        | Port mismatch/server down | Sync to `50051`; run server first. Try IPv4: `127.0.0.1:50051`.                |
| IPv6 bind fails                             | Network config            | Fallback to `0.0.0.0:50051` in server.                                         |

- **Clean Rebuild**: `cargo clean && cargo build`.
- **Debug**: Add `--verbose` to cargo; check logs for `Status` errors.
- **Versions**: Tested with Rust 1.80+, Tonic 0.14.2, Protoc 3.12+.

## Development & Contributing

- **Run with Hot Reload**: Use `cargo watch -x run --bin server` (add `cargo add cargo-watch`).
- **Linting**: Add `cargo fmt` and `cargo clippy` to pre-commit hooks.
- **Contribute**: Fork, PR with tests. Issues welcome for expansions (e.g., multi-service proto).

## License

MIT License—use freely, attribute if you like. See [LICENSE](LICENSE) for details.

## Acknowledgments

Inspired by Tonic's [official tutorial](https://github.com/hyperium/tonic-book). Built collaboratively—shoutout to the Rust gRPC community!

---
