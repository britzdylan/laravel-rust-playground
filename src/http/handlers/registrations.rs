use laravel::auth::{Auth, EmailVerification};
use laravel::hash::Password;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::email_verifications;
use crate::lang::account_locale;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Registration {
    #[validate(required, max_length(30))]
    pub first_name: String,
    #[validate(required, max_length(30))]
    pub last_name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(254), unique(User::email))]
    pub email: String,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

pub async fn create() -> Page {
    head::merge(Head::new().title(lang::get!("Create an account")));

    inertia::render("auth/Register", props! {})
}

pub async fn store(
    auth: Auth<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<Registration>,
) -> laravel::Result<Redirect> {
    let locale = account_locale();

    actions::auth::register(&auth, &verification, &form, locale).await?;

    Ok(redirect!(email_verifications::create))
}
