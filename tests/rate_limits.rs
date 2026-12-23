use app::mail::{ResetYourPassword, VerifyYourEmail};
use app::models::User;
use laravel::mail;
use laravel::rate_limit::TooManyAttempts;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

/// Each request comes from its own client, so that only the limit under test can refuse it.
fn client(number: u8) -> [u8; 4] {
    [203, 0, 113, number]
}

/// Ask for a reset link on the web route for an odd client, and on the API route for an even one.
async fn forgot_password(app: &Application, email: &str, number: u8) -> TestResponse {
    if number % 2 == 1 {
        app.post("/forgot-password")
            .with_ip(client(number))
            .form([("email", email)])
            .await
    } else {
        app.post("/api/auth/forgot-password")
            .with_ip(client(number))
            .json(json!({ "email": email }))
            .await
    }
}

fn registration(email: &str) -> serde_json::Value {
    json!({
        "first_name": "Ada",
        "last_name": "Lovelace",
        "email": email,
        "password": "Secret123",
        "password_confirmation": "Secret123",
    })
}

async fn wrong_password_web(app: &Application, email: &str) -> TestResponse {
    app.post("/login").form([("email", email), ("password", "wrong")]).await
}

async fn wrong_password_api(app: &Application, email: &str) -> TestResponse {
    app.post("/api/auth/login")
        .json(json!({ "email": email, "password": "wrong" }))
        .await
}

#[laravel::test]
async fn the_fourth_email_for_an_address_is_refused_from_any_client(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();
    let user = User::factory().create().await?;

    for number in 1..=3 {
        assert!(forgot_password(&app, &user.email, number).await.status().as_u16() < 400);
    }

    for number in 4..=5 {
        forgot_password(&app, &user.email, number)
            .await
            .assert_status(429)
            .assert_error::<TooManyAttempts>();
    }

    let refused = forgot_password(&app, &user.email.to_uppercase(), 6).await;
    refused.assert_status(429);
    assert!(refused.header("retry-after").is_some());

    // Another address has its own count.
    forgot_password(&app, "other@example.com", 7).await.assert_redirect();

    Ok(())
}

#[laravel::test]
async fn known_and_unknown_addresses_get_the_same_answers(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();
    let user = User::factory().create().await?;
    let answers = async |email: &str, first_client: u8| {
        let mut answers = Vec::new();

        for number in 0..4 {
            let response = app
                .post("/api/auth/forgot-password")
                .with_ip(client(first_client + number))
                .json(json!({ "email": email }))
                .await;
            answers.push((response.status().as_u16(), response.json()));
        }

        answers
    };

    let known = answers(&user.email, 0).await;
    let unknown = answers("nobody@example.com", 10).await;

    assert_eq!(known, unknown);
    assert_eq!(
        known.iter().map(|(status, _)| *status).collect::<Vec<_>>(),
        [200, 200, 200, 429]
    );

    Ok(())
}

#[laravel::test]
async fn the_email_limit_resets_with_time(app: Application) {
    let _mail = mail::fake();

    for number in 1..=3 {
        forgot_password(&app, "ada@example.com", number * 2).await.assert_ok();
    }

    // Not 5 minutes after, although the limit is 3 in 15 minutes.
    app.travel(14.minutes());
    forgot_password(&app, "ada@example.com", 2).await.assert_status(429);

    app.travel(1.minute());
    forgot_password(&app, "ada@example.com", 2).await.assert_ok();
    forgot_password(&app, "ada@example.com", 2).await.assert_status(429);

    app.travel(45.minutes());
    for _ in 0..3 {
        forgot_password(&app, "ada@example.com", 2).await.assert_ok();
    }
    forgot_password(&app, "ada@example.com", 2).await.assert_status(429);
}

#[laravel::test]
async fn every_email_to_an_address_counts(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    app.post("/api/auth/register")
        .json(registration("ada@example.com"))
        .await
        .assert_created();
    let user = User::query()
        .filter(User::email.eq("ada@example.com"))
        .first_or_fail()
        .await?;

    app.post("/verify-email").acting_as(&user).await.assert_redirect();
    forgot_password(&app, &user.email, 2).await.assert_ok();

    app.post("/api/auth/email/verification-notification")
        .acting_as(&user)
        .await
        .assert_status(429);
    app.post("/verify-email").acting_as(&user).await.assert_status(429);
    forgot_password(&app, &user.email, 3).await.assert_status(429);

    assert_eq!(mail.queued::<VerifyYourEmail>().len(), 2);
    assert_eq!(mail.queued::<ResetYourPassword>().len(), 1);

    Ok(())
}

#[laravel::test]
async fn a_refused_registration_makes_no_account(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();

    for number in 1..=3 {
        forgot_password(&app, "ada@example.com", number).await;
    }

    app.post("/register")
        .form([
            ("first_name", "Ada"),
            ("last_name", "Lovelace"),
            ("email", "ada@example.com"),
            ("password", "Secret123"),
            ("password_confirmation", "Secret123"),
        ])
        .await
        .assert_status(429)
        .assert_guest();
    app.post("/api/auth/register")
        .json(registration("ada@example.com"))
        .await
        .assert_status(429)
        .assert_guest();

    assert_eq!(User::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn web_and_api_sign_ins_share_the_attempts_of_an_address(app: Application) -> laravel::Result<()> {
    // The web route turns letters such as `é` into ASCII for its count.
    for email in ["ada@example.com", "rené@example.com"] {
        for _ in 0..5 {
            wrong_password_web(&app, email).await;
        }

        wrong_password_api(&app, email).await.assert_status(429);
    }

    for _ in 0..5 {
        wrong_password_api(&app, "bo@example.com").await.assert_status(401);
    }
    wrong_password_web(&app, "bo@example.com")
        .await
        .assert_invalid_messages(&[("email", "Too many login attempts.")]);

    Ok(())
}

#[laravel::test]
async fn one_client_cannot_try_many_addresses(app: Application) {
    for number in 0..10 {
        wrong_password_web(&app, &format!("web{number}@example.com"))
            .await
            .assert_redirect();
        wrong_password_api(&app, &format!("api{number}@example.com"))
            .await
            .assert_status(401);
    }

    wrong_password_web(&app, "one-more@example.com")
        .await
        .assert_status(429);
    wrong_password_api(&app, "one-more@example.com")
        .await
        .assert_status(429);

    app.post("/api/auth/login")
        .with_ip(client(1))
        .json(json!({ "email": "one-more@example.com", "password": "wrong" }))
        .await
        .assert_status(401);
}

#[laravel::test]
async fn web_and_api_routes_share_their_limits(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();
    let verified = User::factory().create().await?;

    for number in 0..3 {
        app.post("/forgot-password")
            .form([("email", format!("web{number}@example.com").as_str())])
            .await
            .assert_redirect();
        app.post("/api/auth/forgot-password")
            .json(json!({ "email": format!("api{number}@example.com") }))
            .await
            .assert_ok();

        app.get("/reset-password/x?email=ada@example.com").await.assert_ok();
        app.get("/api/auth/reset-password/x?email=ada@example.com")
            .await
            .assert_bad_request();

        app.post("/reset-password")
            .form([("email", "")])
            .await
            .assert_redirect();
        app.post("/api/auth/reset-password")
            .json(json!({}))
            .await
            .assert_status(422);

        app.post("/verify-email").acting_as(&verified).await.assert_redirect();
        app.post("/api/auth/email/verification-notification")
            .acting_as(&verified)
            .await
            .assert_ok();
    }

    app.post("/forgot-password")
        .form([("email", "ada@example.com")])
        .await
        .assert_status(429);
    app.get("/reset-password/x?email=ada@example.com")
        .await
        .assert_status(429);
    app.post("/reset-password")
        .form([("email", "")])
        .await
        .assert_status(429);
    app.post("/verify-email").acting_as(&verified).await.assert_status(429);

    for number in 0..6 {
        app.post("/api/auth/register")
            .with_ip(client(9))
            .json(registration(&format!("new{number}@example.com")))
            .await
            .assert_created();
    }
    app.post("/register")
        .with_ip(client(9))
        .form([("email", "new@example.com")])
        .await
        .assert_status(429);

    Ok(())
}

#[laravel::test]
async fn each_signed_in_user_has_a_limit(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    for _ in 0..60 {
        app.get("/dashboard").acting_as(&user).await.assert_ok();
        app.get("/api/auth/me").acting_as(&user).await.assert_ok();
    }

    app.get("/dashboard").acting_as(&user).await.assert_status(429);
    app.get("/api/auth/me")
        .with_ip(client(1))
        .acting_as(&user)
        .await
        .assert_status(429);
    app.get("/api/auth/me").acting_as(&other).await.assert_ok();

    app.travel(1.minute());
    app.get("/dashboard").acting_as(&user).await.assert_ok();

    Ok(())
}
