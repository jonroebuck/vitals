# vitals

A minimal Rust library that lets any Axum service expose a `/health` endpoint reporting service name, version, and uptime.

## Usage

Add to your `Cargo.toml`:

```toml
[dependencies]
vitals = { git = "https://github.com/jonroebuck/vitals" }
```

Wire the router into your service:

```rust
use std::sync::Arc;
use vitals::{HealthState, health_router};

let state = Arc::new(HealthState::new("my-service", env!("CARGO_PKG_VERSION")));
let app = Router::new()
    .merge(health_router(state))
    // ...your other routes
```

### Response

`GET /health` returns:

```json
{
  "service": "my-service",
  "version": "0.1.0",
  "status": "ok",
  "uptime_seconds": 42
}
```

The `checks` field is reserved for future dependency checks and will be absent until populated.

## Development

```sh
cargo build
cargo test
cargo clippy --all-targets --all-features -- -D warnings
```

## License

MIT
