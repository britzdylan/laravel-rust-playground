use laravel::foundation::ApplicationBuilder;
use laravel::http::client;
use laravel::mail::{self, Attachment, Message};
use laravel::testing::prelude::*;
use laravel_mailpit::MailpitServiceProvider;

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(MailpitServiceProvider);
        })
}

fn create() -> Application {
    configure().create()
}

fn password_changed() -> Message {
    Message::new()
        .subject("Your password was changed")
        .html("<p>Hi Ada, your password was changed.</p>")
        .text("Hi Ada, your password was changed.")
}

#[laravel::test(app = create)]
async fn emails_are_posted_to_the_mailpit_send_api(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with("*/api/v1/send", json!({ "ID": "mailpit-id" }));

    let sent = mail::mailer("mailpit")
        .to(("ada@example.com", "Ada Lovelace"))
        .bcc("audit@example.com")
        .send(password_changed())
        .await?;

    assert_eq!(sent.id(), Some("mailpit-id"));

    http.assert_sent(|request| {
        let body = request.data();

        request.url().ends_with("/api/v1/send")
            && body["Subject"] == "Your password was changed"
            && body["To"] == json!([{ "Email": "ada@example.com", "Name": "Ada Lovelace" }])
            && body["Bcc"] == json!(["audit@example.com"])
            && body["HTML"].as_str().is_some_and(|html| html.contains("Hi Ada"))
            && body["Text"].as_str().is_some_and(|text| text.contains("Hi Ada"))
    });

    Ok(())
}

#[laravel::test(app = create)]
async fn attachments_are_base64_encoded(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with("*/api/v1/send", json!({ "ID": "mailpit-id" }));

    mail::mailer("mailpit")
        .to("ada@example.com")
        .send(
            Message::new()
                .subject("Your invoice")
                .text("Attached.")
                .attach(Attachment::from_bytes("hello", "invoice.txt")),
        )
        .await?;

    http.assert_sent(|request| {
        request.data()["Attachments"][0]["Filename"] == "invoice.txt"
            && request.data()["Attachments"][0]["Content"] == "aGVsbG8="
    });

    Ok(())
}

#[laravel::test(app = create)]
async fn a_rejected_email_is_an_error(_app: Application) {
    let _http = client::fake().with(
        "*/api/v1/send",
        client::response().status(400).json(json!({ "Error": "invalid From" })),
    );

    let result = mail::mailer("mailpit")
        .to("ada@example.com")
        .send(password_changed())
        .await;

    assert!(result.is_err());
}
