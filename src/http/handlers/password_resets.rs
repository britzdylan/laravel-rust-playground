use laravel::auth::Passwords;
use laravel::hash::Password;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::prelude::*;

use crate::http::handlers::sessions;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(required)]
    pub token: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

#[laravel::query]
pub struct ResetLink {
    #[default]
    pub email: String,
}

#[laravel::auth::page(reset_password)]
pub async fn create(
    passwords: Passwords<User>,
    Params(token): Params<String>,
    Query(ResetLink { email }): Query<ResetLink>,
) -> laravel::Result<Page> {
    let valid = passwords.validate(&email, &token).await?.is_some();
    let title = if valid {
        lang::get!("Choose a new password")
    } else {
        lang::get!("This link has expired")
    };
    head::merge(Head::new().title(title));

    Ok(inertia::render(
        "auth/ResetPassword",
        props! { token => token, email => email, valid => valid },
    ))
}

pub async fn store(passwords: Passwords<User>, Valid(form): Valid<ResetPassword>) -> laravel::Result<Redirect> {
    passwords.reset(&form.email, &form.token, &form.password).await?;

    Ok(redirect!(sessions::create).with("status", lang::get!("Your password has been reset.")))
}
