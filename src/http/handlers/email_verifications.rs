use laravel::auth::{EmailVerification, InvalidVerificationLink, MustVerifyEmail};
use laravel::head::{self, Head};
use laravel::inertia::{self, props};
use laravel::lang;
use laravel::prelude::*;
use laravel::url::InvalidSignature;

use crate::actions::auth::send_verification_link;
use crate::http::handlers::dashboard;
use crate::models::User;

#[laravel::auth::page(verification_notice)]
pub async fn create(Authenticated(user): Authenticated<User>) -> Response {
    if user.has_verified_email() {
        return Redirect::intended(dashboard::show, ()).into_response();
    }

    head::merge(Head::new().title(lang::get!("Check your inbox")));

    inertia::render("auth/VerifyEmail", props! { email => &user.email }).into_response()
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    verification: EmailVerification<User>,
) -> laravel::Result<Redirect> {
    if user.has_verified_email() {
        return Ok(Redirect::intended(dashboard::show, ()));
    }

    send_verification_link(&verification, &user).await?;

    Ok(Redirect::back().with("status", lang::get!("We've sent you a new verification link.")))
}

#[laravel::auth::page(verify_email)]
pub async fn show(verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    if let Err(error) = verification.verify().await {
        if error.is::<InvalidSignature>() || error.is::<InvalidVerificationLink>() {
            return Ok(redirect!(create).with(
                "status",
                lang::get!("That verification link has expired or is invalid. Please request a new one."),
            ));
        }

        return Err(error);
    }

    Ok(Redirect::intended(dashboard::show, ()).with("status", lang::get!("Your email is verified.")))
}
