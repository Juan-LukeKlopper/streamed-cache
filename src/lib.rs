use async_trait::async_trait;
use futures::{stream::BoxStream, FutureExt, StreamExt, TryStreamExt};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

pub type City = String;
pub type Temperature = u64;

#[async_trait]
pub trait Api: Send + Sync + 'static {
    async fn fetch(&self) -> Result<HashMap<City, Temperature>, String>;
    async fn subscribe(&self) -> BoxStream<'_, Result<(City, Temperature), String>>;
}

pub struct StreamCache {
    results: Arc<Mutex<HashMap<String, u64>>>,
}

impl StreamCache {
    pub fn new(api: impl Api) -> Self {
        let instance = Self {
            results: Arc::new(Mutex::new(HashMap::new())),
        };
        instance.update_in_background(api);
        instance
    }

    pub fn get(&self, key: &str) -> Option<u64> {
        let results = self.results.lock().expect("poisoned");
        results.get(key).copied()
    }

    pub fn update_in_background(&self, api: impl Api) {
        // Clone the `results` Arc to move into the async task
        let results_clone = Arc::clone(&self.results);

        // Spawn a new asynchronous task using Tokio
        tokio::spawn(async move {
            // Create futures for fetching and subscribing, and fuse them for use in select macro
            let fetch_future = api.fetch().fuse();
            let mut subscribe_stream = api.subscribe().await.fuse();

            // Pin the fetch future so it can be polled by select macro
            futures::pin_mut!(fetch_future);

            // continuously process incoming data
            loop {
                futures::select! {
                    // Handle the fetch future when it completes
                    fetch_result = fetch_future => {
                        match fetch_result {
                            Ok(initial) => {
                                // Acquire a lock to update the cache
                                let mut result = results_clone.lock().expect("poisoned lock");
                                for (city, temp) in initial {
                                    // Insert only if the city is not already in the cache
                                    result.entry(city).or_insert(temp);
                                }
                            }
                            Err(e) => {
                                println!("error: {:?}", e);
                            }
                        }
                    },
                    // Handle incoming updates from the subscribe stream
                    item = subscribe_stream.try_next() => {
                        match item {
                            Ok(Some((city, temp))) => {
                                // Again acquire a lock to update the cache
                                let mut result = results_clone.lock().expect("poisoned lock");
                                // Insert/update the temperature for the city
                                result.insert(city, temp);
                            },
                            Ok(None) => {
                                // Stream has ended; exit the loop
                                break;
                            },
                            Err(e) => {
                                println!("subscribe error: {:?}", e);
                            },
                        }
                    },
                    // If both futures have completed, break out of the loop
                    complete => break,
                }
            }
        });
    }
}
