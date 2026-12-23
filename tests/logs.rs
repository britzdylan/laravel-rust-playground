use std::fs;
use std::path::PathBuf;

use app::models::User;
use laravel::testing::prelude::*;
use serde_json::Value;

fn directory() -> PathBuf {
    std::env::temp_dir().join(format!("app-logs-{}", std::process::id()))
}

/// Writes JSON lines, as production does. Nothing listens on the mail port, so each email fails.
fn logging_app() -> Application {
    app::testing::configure()
        .with_envs([
            ("LOG_CHANNEL", "daily"),
            ("LOG_FORMAT", "json"),
            ("LOG_LEVEL", "info"),
            ("QUEUE_CONNECTION", "database"),
            ("MAIL_MAILER", "smtp"),
            ("MAIL_HOST", "127.0.0.1"),
            ("MAIL_PORT", "1"),
            // As in production without tracing: the SDK is on, and no endpoint is set.
            ("OTEL_SDK_DISABLED", "false"),
            ("OTEL_EXPORTER_OTLP_ENDPOINT", ""),
            ("OTEL_EXPORTER_OTLP_TRACES_ENDPOINT", ""),
        ])
        .with_config(|config, _| config.logging.path = directory())
        .create()
}

/// The logger belongs to the whole process, so this file has one test.
#[laravel::test(app = logging_app)]
async fn a_failed_job_logs_its_name_its_error_and_who_queued_it(app: Application) -> laravel::Result<()> {
    assert_eq!(app.config().opentelemetry.endpoint, None);
    let logger = app.init_logging()?;
    let user = User::factory().unverified().create().await?;

    app.post("/verify-email")
        .acting_as(&user)
        .header("x-request-id", "request-of-ada")
        .await
        .assert_session_has("status", "We've sent you a new verification link.");

    // The job has three attempts, with a delay between them.
    for _ in 0..3 {
        app.command("queue:work --stop-when-empty").await.assert_successful();
        app.travel(1.hours());
    }

    drop(logger);
    let mut lines = Vec::new();
    for file in fs::read_dir(directory())? {
        for line in fs::read_to_string(file?.path())?.lines() {
            lines.push(serde_json::from_str::<Value>(line)?);
        }
    }
    fs::remove_dir_all(directory())?;

    let failure = lines
        .iter()
        .find(|line| line["level"] == "error")
        .expect("an error line for the failed job");
    assert_eq!(failure["job"]["name"], "laravel.mail.deliver.v1");
    assert_eq!(failure["job"]["attempt"], 3);
    assert!(
        failure["message"]
            .as_str()
            .is_some_and(|message| message.contains("127.0.0.1:1 couldn't be reached"))
    );
    assert_eq!(
        failure["context"],
        json!({ "request_id": "request-of-ada", "user_id": user.id })
    );

    Ok(())
}
