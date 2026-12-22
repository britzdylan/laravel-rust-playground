use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::lang::PAGE_TEXT_GROUPS;
use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let mut props = props! {
            name => laravel::config().app.name.clone(),
            auth => json!({ "user": user }),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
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
