use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequireVerifiedEmail};
use laravel::prelude::*;

use crate::http::handlers::{
    appearance, dashboard, email_verifications, password_reset_links, password_resets, registrations, sessions, welcome,
};
use crate::http::limits;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/register", registrations::create);
        route
            .post("/register", registrations::store)
            .middleware(limits::registrations());

        route.get("/login", sessions::create);
        route.post("/login", sessions::store).middleware(limits::sign_ins());

        route.get("/forgot-password", password_reset_links::create);
        route
            .post("/forgot-password", password_reset_links::store)
            .middleware(limits::password_reset_links());

        route
            .get("/reset-password/{token}", password_resets::create)
            .middleware(limits::password_reset_checks());
        route
            .post("/reset-password", password_resets::store)
            .middleware(limits::password_resets());
    });

    // `signed_in` counts by user, so it must run after `Authenticate`.
    route
        .middleware(Authenticate)
        .middleware(limits::signed_in())
        .group(|route| {
            route.post("/logout", sessions::destroy);

            route.get("/verify-email", email_verifications::create);
            route
                .post("/verify-email", email_verifications::store)
                .middleware(limits::verification_resends());
            route
                .get("/verify-email/{id}/{hash}", email_verifications::show)
                .middleware(limits::verifications());

            route.middleware(RequireVerifiedEmail).group(|route| {
                route.get("/dashboard", dashboard::show);
                route.redirect("/settings", "/settings/appearance");
                route.get("/settings/appearance", appearance::show);
            });
        });

    route.fallback(async || laravel::abort(404));
}
