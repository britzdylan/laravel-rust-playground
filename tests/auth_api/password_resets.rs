use app::mail::PasswordChanged;
use app::models::User;
use laravel::auth::ResetPasswordEmail;
use laravel::mail::{self, MailFake};
use laravel::testing::prelude::*;

async fn reset_token(app: &Application, mail: &MailFake, user: &User) -> String {
    app.post("/api/auth/forgot-password")
        .json(json!({ "email": user.email }))
        .await
        .assert_ok()
        .assert_json(json!({ "success": true, "message": "M_AUTH_RESET_PASSWORD_REQUEST" }));

    mail.queued::<ResetPasswordEmail>()[0].mailable().token.clone()
}

#[laravel::test]
async fn unknown_emails_get_the_same_answer(app: Application) {
    let mail = mail::fake();

    app.post("/api/auth/forgot-password")
        .json(json!({ "email": "nobody@example.com" }))
        .await
        .assert_ok()
        .assert_json(json!({ "message": "M_AUTH_RESET_PASSWORD_REQUEST" }));

    mail.assert_nothing_sent();
}

#[laravel::test]
async fn reset_links_can_be_checked(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    let token = reset_token(&app, &mail, &user).await;

    app.get(format!("/api/auth/reset-password/{token}?email={}", user.email))
        .await
        .assert_ok()
        .assert_json(json!({ "message": "M_AUTH_VALIDATE_PASSWORD_RESET" }));

    app.get(format!("/api/auth/reset-password/not-a-token?email={}", user.email))
        .await
        .assert_bad_request()
        .assert_json(json!({ "success": false, "message": "E_INVALID_TOKEN" }));

    Ok(())
}

#[laravel::test]
async fn users_can_reset_their_password(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    let token = reset_token(&app, &mail, &user).await;

    app.post("/api/auth/reset-password")
        .json(json!({
            "token": token,
            "email": user.email,
            "password": "NewSecret123",
            "password_confirmation": "NewSecret123",
        }))
        .await
        .assert_ok()
        .assert_json(json!({ "message": "M_AUTH_UPDATE_PASSWORD" }));

    mail.assert_queued_to::<PasswordChanged>(&user);

    app.post("/api/auth/login")
        .json(json!({ "email": user.email, "password": "NewSecret123" }))
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_bad_token_cannot_reset_a_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/auth/reset-password")
        .json(json!({
            "token": "not-a-token",
            "email": user.email,
            "password": "NewSecret123",
            "password_confirmation": "NewSecret123",
        }))
        .await
        .assert_bad_request()
        .assert_json(json!({ "message": "E_INVALID_TOKEN" }));

    Ok(())
}
