use app::http::handlers::{dashboard, email_verifications};
use app::mail::Welcome;
use app::models::User;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn unverified_users_are_sent_to_the_verification_notice(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_redirect_to_route(email_verifications::create, ());

    app.get("/verify-email")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("auth/VerifyEmail")
        .equals("email", &user.email);

    Ok(())
}

#[laravel::test]
async fn verified_users_skip_the_notice(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/verify-email")
        .acting_as(&user)
        .await
        .assert_redirect_to_route(dashboard::show, ());

    Ok(())
}

#[laravel::test]
async fn users_can_verify_their_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.post("/verify-email")
        .acting_as(&user)
        .await
        .assert_redirect()
        .assert_session_has("status", "We've sent you a new verification link.");

    let link = mail.queued::<VerificationEmail>()[0].mailable().url.clone();

    app.get(&link)
        .acting_as(&user)
        .await
        .assert_redirect_to_route(dashboard::show, ());

    let user = User::find_or_fail(user.id).await?;

    assert!(user.email_verified_at.is_some());
    mail.assert_queued_to::<Welcome>(&user);

    Ok(())
}

#[laravel::test]
async fn a_tampered_link_returns_to_the_notice(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get(format!("/verify-email/{}/not-the-hash", user.id))
        .acting_as(&user)
        .await
        .assert_redirect_to_route(email_verifications::create, ());

    assert!(User::find_or_fail(user.id).await?.email_verified_at.is_none());

    Ok(())
}
