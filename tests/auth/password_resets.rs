use app::http::handlers::sessions;
use app::mail::PasswordChanged;
use app::models::User;
use laravel::auth::ResetPasswordEmail;
use laravel::mail;
use laravel::testing::prelude::*;

const SENT: &str = "If that email has an account, we've sent it a password reset link.";

#[laravel::test]
async fn users_can_request_a_reset_link(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect()
        .assert_session_has("status", SENT);

    mail.assert_queued_to::<ResetPasswordEmail>(&user);

    Ok(())
}

#[laravel::test]
async fn unknown_emails_get_the_same_answer(app: Application) {
    let mail = mail::fake();

    app.post("/forgot-password")
        .form([("email", "nobody@example.com")])
        .await
        .assert_session_has("status", SENT);

    mail.assert_nothing_sent();
}

#[laravel::test]
async fn the_reset_page_checks_the_link(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await;

    let token = mail.queued::<ResetPasswordEmail>()[0].mailable().token.clone();

    app.get(format!("/reset-password/{token}?email={}", user.email))
        .await
        .assert_inertia()
        .component("auth/ResetPassword")
        .equals("valid", true);

    app.get(format!("/reset-password/not-a-token?email={}", user.email))
        .await
        .assert_inertia()
        .equals("valid", false);

    Ok(())
}

#[laravel::test]
async fn users_can_reset_their_password(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await;

    let token = mail.queued::<ResetPasswordEmail>()[0].mailable().token.clone();

    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "NewSecret123"),
            ("password_confirmation", "NewSecret123"),
        ])
        .await
        .assert_redirect_to_route(sessions::create, ());

    mail.assert_queued_to::<PasswordChanged>(&user);

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "NewSecret123")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}
