use app::models::User;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn unverified_users_can_request_a_new_link(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.post("/api/auth/email/verification-notification")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json(json!({ "message": "M_AUTH_ACTIVATE_ACCOUNT_REQUEST" }));

    mail.assert_queued_to::<VerificationEmail>(&user);

    Ok(())
}

#[laravel::test]
async fn verified_users_are_told_so(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/api/auth/email/verification-notification")
        .acting_as(&user)
        .await
        .assert_json(json!({ "message": "M_AUTH_EMAIL_ALREADY_VERIFIED" }));

    mail.assert_nothing_sent();

    Ok(())
}
