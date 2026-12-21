use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_unauthenticated(app: Application) {
    app.get("/api/auth/me")
        .await
        .assert_unauthorized()
        .assert_json(json!({ "success": false, "message": "E_UNAUTHENTICATED", "status": 401 }));
}

#[laravel::test]
async fn users_get_themselves(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/api/auth/me")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json(json!({
            "success": true,
            "message": "M_AUTH_USER",
            "data": { "id": user.id, "email": user.email },
        }))
        .assert_json_missing_path("data.password")
        .assert_json_missing_path("data.remember_token");

    Ok(())
}
