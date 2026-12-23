use app::mail::{PasswordChanged, ResetYourPassword, VerifyYourEmail, Welcome};
use app::models::User;
use laravel::mail;
use laravel::testing::prelude::*;

fn acme() -> Application {
    app::testing::configure().with_env("APP_NAME", "Acme").create()
}

#[laravel::test(app = acme)]
async fn each_page_title_ends_with_the_application_name(app: Application) -> laravel::Result<()> {
    app.get("/").await.assert_head().title("Acme");

    for (path, title) in [
        ("/login", "Log in · Acme"),
        ("/register", "Create an account · Acme"),
        ("/forgot-password", "Forgot your password? · Acme"),
        ("/reset-password/not-a-token", "This link has expired · Acme"),
    ] {
        app.get(path).await.assert_head().title(title);
    }

    let user = User::factory().create().await?;
    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_head()
        .title("Dashboard · Acme");
    app.get("/settings/appearance")
        .acting_as(&user)
        .await
        .assert_head()
        .title("Appearance · Acme");

    let unverified = User::factory().unverified().create().await?;
    app.get("/verify-email")
        .acting_as(&unverified)
        .await
        .assert_head()
        .title("Check your inbox · Acme");

    Ok(())
}

#[laravel::test(app = acme)]
async fn a_working_reset_link_has_its_own_title(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await;

    let link = mail.queued::<ResetYourPassword>()[0].mailable().url.clone();
    app.get(&link).await.assert_head().title("Choose a new password · Acme");

    Ok(())
}

#[laravel::test(app = acme)]
async fn pages_and_emails_use_the_application_name(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.get("/login").await.assert_inertia().equals("name", "Acme");

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await;
    let token = mail.queued::<ResetYourPassword>()[0].mailable().token.clone();
    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "NewSecret123"),
            ("password_confirmation", "NewSecret123"),
        ])
        .await
        .assert_redirect();

    app.post("/verify-email").acting_as(&user).await.assert_redirect();
    let link = mail.queued::<VerifyYourEmail>()[0].mailable().url.clone();
    app.get(&link).acting_as(&user).await.assert_redirect();

    let emails = [
        mail.queued::<ResetYourPassword>()[0].html().map(str::to_owned),
        mail.queued::<PasswordChanged>()[0].html().map(str::to_owned),
        mail.queued::<VerifyYourEmail>()[0].html().map(str::to_owned),
        mail.queued::<Welcome>()[0].html().map(str::to_owned),
    ];

    for html in emails {
        let html = html.unwrap();
        assert!(html.contains("Acme"), "no application name in {html}");
        assert!(!html.contains("Laravel"), "a fixed name in {html}");
    }

    Ok(())
}
