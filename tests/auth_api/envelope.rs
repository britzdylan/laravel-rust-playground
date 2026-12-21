use laravel::testing::prelude::*;

#[laravel::test]
async fn unknown_api_routes_use_the_envelope(app: Application) {
    app.get("/api/nothing-here")
        .await
        .assert_not_found()
        .assert_json(json!({ "success": false, "message": "E_NOT_FOUND", "status": 404 }));
}

#[laravel::test]
async fn web_errors_keep_their_own_format(app: Application) {
    app.get("/nothing-here")
        .header("accept", "application/json")
        .await
        .assert_not_found()
        .assert_json_missing_path("success");
}

#[laravel::test]
async fn cross_site_requests_are_rejected(app: Application) {
    app.post("/api/auth/login")
        .header("sec-fetch-site", "cross-site")
        .json(json!({ "email": "ada@example.com", "password": "Secret123" }))
        .await
        .assert_forbidden()
        .assert_json(json!({ "success": false, "message": "E_TOKEN_MISMATCH" }));
}
