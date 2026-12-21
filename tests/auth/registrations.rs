use app::http::handlers::{dashboard, email_verifications};
use app::models::User;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::testing::prelude::*;

fn registration(email: &str) -> [(&str, &str); 5] {
    [
        ("first_name", "Ada"),
        ("last_name", "Lovelace"),
        ("email", email),
        ("password", "Secret123"),
        ("password_confirmation", "Secret123"),
    ]
}

#[laravel::test]
async fn guests_see_the_registration_page(app: Application) {
    app.get("/register").await.assert_inertia().component("auth/Register");
}

#[laravel::test]
async fn guests_can_register(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    let response = app.post("/register").form(registration("Ada@Example.com")).await;

    let user = User::query()
        .filter(User::email.eq("ada@example.com"))
        .first_or_fail()
        .await?;

    assert_eq!(user.first_name, "Ada");
    assert_eq!(user.last_name, "Lovelace");
    assert!(user.email_verified_at.is_none());

    response
        .assert_redirect_to_route(email_verifications::create, ())
        .assert_authenticated_as(&user);

    mail.assert_queued_to::<VerificationEmail>(&user);

    Ok(())
}

#[laravel::test]
async fn passwords_need_mixed_case_and_a_number(app: Application) {
    let mut form = registration("ada@example.com");
    form[3].1 = "password";
    form[4].1 = "password";

    app.post("/register")
        .form(form)
        .await
        .assert_invalid(&["password"])
        .assert_guest();
}

#[laravel::test]
async fn emails_must_be_unique(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/register")
        .form(registration(&user.email))
        .await
        .assert_invalid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn logged_in_users_are_sent_home_from_the_registration_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/register")
        .acting_as(&user)
        .await
        .assert_redirect_to_route(dashboard::show, ());

    Ok(())
}
