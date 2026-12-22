use laravel::auth::{EmailVerification, InvalidVerificationLink, MustVerifyEmail};
use laravel::head::{self, Head};
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::url::InvalidSignature;
use laravel_rust_localization::trans;

use crate::actions::auth::send_verification_link;
use crate::http::handlers::dashboard;
use crate::models::User;

#[laravel::auth::page(verification_notice)]
pub async fn create(Authenticated(user): Authenticated<User>) -> Response {
    if user.has_verified_email() {
        return Redirect::intended(dashboard::show, ()).into_response();
    }

    head::merge(Head::new().title(trans("auth.verify_email.title")));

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

    Ok(Redirect::back().with("status", trans("auth.verify_email.sent")))
}

#[laravel::auth::page(verify_email)]
pub async fn show(verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    if let Err(error) = verification.verify().await {
        if error.is::<InvalidSignature>() || error.is::<InvalidVerificationLink>() {
            return Ok(redirect!(create).with("status", trans("auth.verify_email.invalid")));
        }

        return Err(error);
    }

    Ok(Redirect::intended(dashboard::show, ()).with("status", trans("auth.verify_email.verified")))
}
