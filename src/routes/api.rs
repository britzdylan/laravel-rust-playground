use laravel::auth::Authenticate;
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::api::{
    current_user, email_verifications, password_reset_links, password_resets, registrations, sessions,
};
use crate::http::limits;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.prefix("/auth").group(|route| {
        route
            .post("/register", registrations::store)
            .middleware(limits::registrations());
        route.post("/login", sessions::store).middleware(limits::sign_ins());

        route
            .post("/forgot-password", password_reset_links::store)
            .middleware(limits::password_reset_links());
        route
            .get("/reset-password/{token}", password_resets::show)
            .middleware(limits::password_reset_checks());
        route
            .post("/reset-password", password_resets::store)
            .middleware(limits::password_resets());

        route
            .middleware(Authenticate)
            .middleware(limits::signed_in())
            .group(|route| {
                route.get("/me", current_user::show);
                route.delete("/logout", sessions::destroy);
                route
                    .post("/email/verification-notification", email_verifications::store)
                    .middleware(limits::verification_resends());
            });
    });
}
