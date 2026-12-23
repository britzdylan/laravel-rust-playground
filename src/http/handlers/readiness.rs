use std::collections::BTreeSet;

use laravel::config::cache::StoreConfig;
use laravel::config::queue::ConnectionConfig;
use laravel::config::session::Driver;
use laravel::db;
use laravel::prelude::*;
use laravel::redis::{self, client};
use laravel::task;

use crate::http::codes;
use crate::http::envelope::Envelope;

/// Why the application can't serve. The error handler logs it, and the response leaves it out.
#[derive(Debug, thiserror::Error)]
#[error("{service} isn't ready: {cause}")]
struct NotReady {
    service: &'static str,
    cause: laravel::Error,
}

pub async fn show() -> laravel::Result<Envelope<()>> {
    check("Postgres", async {
        db::query!("SELECT 1").statement().await?;
        Ok(())
    })
    .await?;

    for connection in redis_connections() {
        check("Redis", async {
            let mut connection = redis::connection(&connection)?;
            client::cmd("PING").query_async::<()>(&mut connection).await?;
            Ok(())
        })
        .await?;
    }

    Ok(Envelope::message(codes::M_READY))
}

async fn check(service: &'static str, ping: impl Future<Output = laravel::Result<()>>) -> laravel::Result<()> {
    // A service that doesn't answer must not hold the probe.
    task::timeout(3.seconds(), ping)
        .await
        .flatten()
        .map_err(|cause| laravel::Error::new(503, NotReady { service, cause }))
}

/// The Redis connections of the drivers in use. Without such a driver, Redis isn't checked.
fn redis_connections() -> BTreeSet<String> {
    let config = laravel::config();

    let cache = match config.cache.stores.get(&config.cache.default) {
        Some(StoreConfig::Redis(store)) => Some(store.connection.clone()),
        _ => None,
    };
    let queue = match config.queue.connections.get(&config.queue.default) {
        Some(ConnectionConfig::Redis(queue)) => Some(queue.connection.clone()),
        _ => None,
    };
    let session = (config.session.driver == Driver::Redis)
        .then(|| config.session.connection.clone().unwrap_or_else(|| "default".into()));

    [cache, queue, session].into_iter().flatten().collect()
}
