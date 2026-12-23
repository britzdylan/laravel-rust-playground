use laravel::auth::Passwords;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::prelude::*;

use crate::actions::auth::send_reset_link;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPassword {
    #[transform(lowercase)]
    #[validate(required, email, max_length(254))]
    pub email: String,
}

pub async fn create() -> Page {
    head::merge(Head::new().title(lang::get!("Forgot your password?")));

    inertia::render("auth/ForgotPassword", props! {})
}

pub async fn store(passwords: Passwords<User>, Valid(form): Valid<ForgotPassword>) -> laravel::Result<Redirect> {
    send_reset_link(&passwords, &form.email).await?;

    Ok(Redirect::back().with(
        "status",
        lang::get!("If that email has an account, we've sent it a password reset link."),
    ))
}
