use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::User;

/// The groups of texts that pages get. The rest, such as validation and email texts, stays on the server.
pub const PAGE_TEXT_GROUPS: &[&str] = &[
    "auth",
    "codes",
    "dashboard",
    "error",
    "layout",
    "settings",
    "ui",
    "welcome",
];

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let mut props = props! {
            name => laravel::config().app.name.clone(),
            auth => json!({ "user": user }),
            // A partial reload must also get it, or the page keeps the message of the last response.
            status => inertia::always(request.session().ok().and_then(|session| session.get::<String>("status"))),
        };
        // Adds `locale`, `dir` and `translations`.
        props.extend(laravel_rust_localization::inertia::shared(PAGE_TEXT_GROUPS));

        Ok(props)
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
