use laravel::auth::Authenticate;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::api::{
    current_user, email_verifications, password_reset_links, password_resets, registrations, sessions,
};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.prefix("/auth").group(|route| {
        route
            .post("/register", registrations::store)
            .middleware(Throttle::per_minute(6).bucket("register"));
        route.post("/login", sessions::store);

        route
            .post("/forgot-password", password_reset_links::store)
            .middleware(Throttle::per_minute(6).bucket("password-reset-links"));
        route
            .get("/reset-password/{token}", password_resets::show)
            .middleware(Throttle::per_minute(6).bucket("password-reset-checks"));
        route.post("/reset-password", password_resets::store);

        route.middleware(Authenticate).group(|route| {
            route.get("/me", current_user::show);
            route.delete("/logout", sessions::destroy);
            route
                .post("/email/verification-notification", email_verifications::store)
                .middleware(Throttle::per_minute(6).bucket("verification-resend"));
        });
    });
}
