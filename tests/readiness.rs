use laravel::testing::prelude::*;

/// Nothing listens on port 1.
const NO_POSTGRES: &str = "postgres://postgres:secret-password@127.0.0.1:1/app";
const NO_REDIS: &str = "redis://:secret-password@127.0.0.1:1";

fn redis_is_down_and_unused() -> Application {
    app::testing::configure().with_env("REDIS_URL", NO_REDIS).create()
}

#[laravel::test(app = redis_is_down_and_unused)]
async fn the_app_is_ready_when_the_database_answers_and_no_driver_uses_redis(app: Application) {
    app.get("/ready")
        .await
        .assert_ok()
        .assert_json(json!({ "success": true, "message": "M_READY", "data": null }));
}

#[tokio::test]
async fn the_app_is_not_ready_when_the_database_is_down() {
    // Not `app::testing::configure()`, which needs the database to refresh it.
    let app = app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("APP_ENV", "testing"), ("DATABASE_URL", NO_POSTGRES)])
        .create();

    let response = app.get("/ready").await;

    response.assert_status(503).assert_json(json!({
        "success": false,
        "message": "E_SERVER_ERROR",
        "status": 503,
    }));
    response.assert_dont_see("127.0.0.1").assert_dont_see("secret-password");
    // The process is alive, so only the readiness check fails.
    app.get("/up").await.assert_ok();
}

#[tokio::test]
async fn the_app_is_not_ready_when_redis_is_down_and_a_driver_uses_it() {
    for driver in ["CACHE_STORE", "SESSION_DRIVER", "QUEUE_CONNECTION"] {
        let app = app::testing::configure()
            .with_envs([(driver, "redis"), ("REDIS_URL", NO_REDIS)])
            .create();

        let status = app.get("/ready").await.status();

        assert_eq!(status.as_u16(), 503, "{driver}=redis");
    }
}
