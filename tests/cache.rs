use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use futures::{future, stream, stream::BoxStream, StreamExt};
use maplit::hashmap;
use streamed_cache::{Api, City, StreamCache, Temperature};
use tokio::sync::Notify;

async fn wait_until(mut condition: impl FnMut() -> bool) {
    tokio::time::timeout(Duration::from_secs(1), async {
        while !condition() {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("condition was not met in time");
}

struct SlowFetchAfterUpdates {
    fetch_gate: Arc<Notify>,
}

#[async_trait]
impl Api for SlowFetchAfterUpdates {
    async fn fetch(&self) -> Result<HashMap<City, Temperature>, String> {
        self.fetch_gate.notified().await;
        Ok(hashmap! {
            "Berlin".to_string() => 29,
            "Paris".to_string() => 31,
        })
    }

    async fn subscribe(&self) -> BoxStream<'_, Result<(City, Temperature), String>> {
        let updates: Vec<Result<(City, Temperature), String>> = vec![
            Ok(("London".to_string(), 27)),
            Ok(("Paris".to_string(), 32)),
        ];
        stream::iter(updates)
            .chain(stream::pending::<Result<(City, Temperature), String>>())
            .boxed()
    }
}

#[tokio::test]
async fn slower_fetch_does_not_overwrite_newer_updates() {
    let api = SlowFetchAfterUpdates {
        fetch_gate: Arc::new(Notify::new()),
    };
    let fetch_gate = Arc::clone(&api.fetch_gate);
    let cache = StreamCache::new(api);

    wait_until(|| cache.get("London") == Some(27) && cache.get("Paris") == Some(32)).await;
    assert_eq!(cache.get("Berlin"), None);

    fetch_gate.notify_one();
    wait_until(|| cache.get("Berlin") == Some(29)).await;

    assert_eq!(cache.get("Berlin"), Some(29));
    assert_eq!(cache.get("London"), Some(27));
    assert_eq!(cache.get("Paris"), Some(32));
}

struct FetchThenUpdate {
    update_gate: Arc<Notify>,
}

#[async_trait]
impl Api for FetchThenUpdate {
    async fn fetch(&self) -> Result<HashMap<City, Temperature>, String> {
        Ok(hashmap! {
            "Berlin".to_string() => 29,
            "Paris".to_string() => 31,
        })
    }

    async fn subscribe(&self) -> BoxStream<'_, Result<(City, Temperature), String>> {
        let gate = Arc::clone(&self.update_gate);
        let update = stream::once(async move {
            gate.notified().await;
            Ok::<_, String>(("Paris".to_string(), 32))
        });
        update
            .chain(stream::pending::<Result<(City, Temperature), String>>())
            .boxed()
    }
}

#[tokio::test]
async fn fetch_loads_snapshot_and_later_updates_override_it() {
    let api = FetchThenUpdate {
        update_gate: Arc::new(Notify::new()),
    };
    let update_gate = Arc::clone(&api.update_gate);
    let cache = StreamCache::new(api);

    wait_until(|| cache.get("Paris") == Some(31) && cache.get("Berlin") == Some(29)).await;

    update_gate.notify_one();
    wait_until(|| cache.get("Paris") == Some(32)).await;

    assert_eq!(cache.get("Berlin"), Some(29));
    assert_eq!(cache.get("Paris"), Some(32));
    assert_eq!(cache.get("Unknown"), None);
}

struct FailingFetch;

#[async_trait]
impl Api for FailingFetch {
    async fn fetch(&self) -> Result<HashMap<City, Temperature>, String> {
        Err("snapshot unavailable".to_string())
    }

    async fn subscribe(&self) -> BoxStream<'_, Result<(City, Temperature), String>> {
        let updates: Vec<Result<(City, Temperature), String>> = vec![
            Ok(("London".to_string(), 27)),
            Ok(("London".to_string(), 28)),
        ];
        stream::iter(updates)
            .chain(stream::pending::<Result<(City, Temperature), String>>())
            .boxed()
    }
}

#[tokio::test]
async fn fetch_error_does_not_stop_subscription_updates() {
    let cache = StreamCache::new(FailingFetch);

    wait_until(|| cache.get("London") == Some(28)).await;

    assert_eq!(cache.get("London"), Some(28));
}

struct SubscribeErrorThenUpdate;

#[async_trait]
impl Api for SubscribeErrorThenUpdate {
    async fn fetch(&self) -> Result<HashMap<City, Temperature>, String> {
        future::pending().await
    }

    async fn subscribe(&self) -> BoxStream<'_, Result<(City, Temperature), String>> {
        let updates: Vec<Result<(City, Temperature), String>> = vec![
            Err("temporary subscribe error".to_string()),
            Ok(("London".to_string(), 27)),
        ];
        stream::iter(updates)
            .chain(stream::pending::<Result<(City, Temperature), String>>())
            .boxed()
    }
}

#[tokio::test]
async fn subscribe_error_does_not_stop_later_updates() {
    let cache = StreamCache::new(SubscribeErrorThenUpdate);

    wait_until(|| cache.get("London") == Some(27)).await;

    assert_eq!(cache.get("London"), Some(27));
}
