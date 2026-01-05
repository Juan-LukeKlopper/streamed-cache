# streamed-cache

A synchronous-read cache kept fresh in the background by two asynchronous sources: a slow full
snapshot `fetch` and a fast incremental `subscribe` stream.

The crate is built on Tokio, futures, and `async-trait`. The implementation is in
[`src/lib.rs`](src/lib.rs).

## Documentation

Interactive design notes, architecture diagrams, and a walkthrough of the concurrency mechanics
are published at:

**https://juan-lukeklopper.github.io/streamed-cache/**

The site source lives in [`docs/`](docs/README.md).

## What it does

A temperature API exposes two ways to read data:

1. `fetch()` — a slow, expensive call returning the current temperature for every tracked city.
2. `subscribe()` — a stream of incremental updates, emitting `(city, temperature)` only when a
   city's temperature changes.

`StreamCache` keeps a background task polling both sources and exposes a synchronous lookup:

- `get(city)` returns the latest value the API has delivered without any `.await` or network call.
- Slow snapshot results never overwrite newer values already delivered by the subscription stream.
- Both arrival orders converge on the newest value.
- Fetch and stream errors are logged without terminating the background task.

## Usage

Implement `Api` for your data source, construct the cache inside a Tokio runtime, and read values
synchronously:

```rust
let cache = StreamCache::new(api);

if let Some(temperature) = cache.get("Berlin") {
    println!("Berlin is {temperature} degrees");
}
```

## Design

| Requirement | Mechanism |
| --- | --- |
| Synchronous `get` | `std::sync::Mutex<HashMap<City, Temperature>>`; `get` locks and copies the value |
| Background updates | `tokio::spawn` owns a cloned `Arc` to the map |
| Concurrent snapshot + stream | `futures::select!` multiplexes the one-shot `fetch` future and `subscribe` stream |
| Latest delivered value wins | subscribe uses `insert`; fetch uses `entry(..).or_insert(..)` |
| Safe loop polling | `.fuse()` + `pin_mut!`; `TryStreamExt::try_next()` adapts the fallible stream |

The full walkthrough in [`docs/`](docs/README.md) covers the `FusedFuture` lifecycle, pinning
`!Unpin` futures, cancellation safety, ordering guarantees, and trade-offs.

## Layout

```text
src/lib.rs                 StreamCache, the Api trait, and the background task
tests/cache.rs             deterministic tests for ordering, errors, and overwrites
docs/                      GitHub Pages design notes and diagrams
docs/diagrams/source/      diagram definitions used to generate the interactive viewers
```

## Development

```sh
cargo test
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
```

The tests use `tokio::sync::Notify` gates to exercise ordering, slow-fetch overwrites, fetch
errors, and subscription errors deterministically.

## Production considerations

The crate is intentionally a compact showcase. For a production service, consider adding
retries/resubscription with backoff, graceful task shutdown, structured logging, and a read-heavy
locking or concurrent-map strategy.

## License

MIT — see [`LICENSE`](LICENSE).
