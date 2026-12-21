use app::models::User;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_can_register(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    let response = app
        .post("/api/auth/register")
        .json(json!({
            "first_name": "Ada",
            "last_name": "Lovelace",
            "email": "ada@example.com",
            "password": "Secret123",
            "password_confirmation": "Secret123",
        }))
        .await;

    let user = User::query()
        .filter(User::email.eq("ada@example.com"))
        .first_or_fail()
        .await?;

    response
        .assert_created()
        .assert_json(json!({
            "success": true,
            "message": "M_AUTH_REGISTER",
            "data": { "id": user.id, "first_name": "Ada", "email_verified_at": null },
        }))
        .assert_json_missing_path("data.password")
        .assert_authenticated_as(&user);

    mail.assert_queued_to::<VerificationEmail>(&user);

    Ok(())
}

#[laravel::test]
async fn invalid_registrations_list_each_field(app: Application) {
    app.post("/api/auth/register")
        .json(json!({ "email": "not-an-email", "password": "short" }))
        .await
        .assert_unprocessable()
        .assert_json(json!({ "success": false, "message": "E_VALIDATION_ERROR", "status": 422 }))
        .assert_invalid(&["first_name", "last_name", "email", "password"]);
}
