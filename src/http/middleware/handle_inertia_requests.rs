use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::lang;
use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let language = lang::for_request(user.as_ref(), request.headers()).await?;
        let locale = language.locale().to_owned();
        let translations_key = format!("translations.{locale}");

        Ok(props! {
            name => laravel::config().app.name.clone(),
            auth => json!({ "user": user }),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            locale => locale,
            translations => inertia::once(async move || language.messages().clone()).once_as(translations_key),
        })
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
