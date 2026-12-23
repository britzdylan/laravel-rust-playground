use laravel::inertia::{self, Props, props};
use laravel::lang;
use laravel::prelude::*;
use serde_json::json;

use crate::lang as texts;
use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let props = props! {
            name => laravel::config().app.name.clone(),
            auth => json!({ "user": user }),
            // A partial reload must also get it, or the page keeps the message of the last response.
            status => inertia::always(request.session().ok().and_then(|session| session.get::<String>("status"))),
            locale => lang::locale(),
            dir => texts::direction(),
            translations => texts::page_texts(),
            codes => texts::code_texts(),
        };

        Ok(props)
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
