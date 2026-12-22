use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::head::{self, Head};
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::Limit;
use laravel_rust_localization::trans;

use crate::http::handlers::dashboard;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
    #[serde(default)]
    pub remember: bool,
}

pub fn login_limit() -> Limit {
    Limit::per_minute(5)
}

#[laravel::auth::page(login)]
pub async fn create() -> Page {
    head::merge(Head::new().title(trans("auth.login.title")));

    inertia::render("auth/Login", props! {})
}

pub async fn store(auth: Auth<User>, Valid(form): Valid<Login>) -> laravel::Result<Redirect> {
    auth.attempt(&form.email, &form.password)
        .remember(form.remember)
        .throttle(login_limit())
        .await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;

    inertia.clear_history();

    Ok(Redirect::to("/"))
}
