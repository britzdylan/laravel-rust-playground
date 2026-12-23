use app::models::User;
use laravel::testing::prelude::*;
use serde_json::Value;

#[laravel::test]
async fn the_settings_pages_are_behind_sign_in(app: Application) -> laravel::Result<()> {
    for path in ["/settings", "/settings/appearance"] {
        app.get(path).await.assert_redirect_to("/login");
    }

    let unverified = User::factory().unverified().create().await?;
    for path in ["/settings", "/settings/appearance"] {
        app.get(path)
            .acting_as(&unverified)
            .await
            .assert_redirect_to("/verify-email");
    }

    Ok(())
}

#[laravel::test]
async fn settings_opens_the_first_settings_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings")
        .acting_as(&user)
        .await
        .assert_redirect_to("/settings/appearance");

    app.get("/settings/appearance")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("settings/Appearance");

    Ok(())
}

#[laravel::test]
async fn a_page_behind_sign_in_gets_the_data_of_the_layout(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Dashboard")
        .equals("auth.user.email", user.email.as_str())
        .equals("auth.user.first_name", user.first_name.as_str())
        .satisfies("translations", |texts: Value| {
            texts["layout"]["settings"] == "Settings"
                && texts["settings"]["appearance"]["title"] == "Appearance"
                && texts["ui"]["close"] == "Close"
        });

    Ok(())
}

/// The client keeps the old props on a partial reload. Without `status` in the answer, the toast
/// would show the last message again.
#[laravel::test]
async fn a_partial_reload_also_gets_the_status(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let page = app.get("/dashboard").acting_as(&user).await.assert_inertia();

    page.reload_only(&["auth"]).await.has("auth").has("status");

    Ok(())
}
