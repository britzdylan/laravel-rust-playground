use laravel::auth::Passwords;
use laravel::prelude::*;

use crate::http::codes;
use crate::http::envelope::{self, Envelope};
use crate::http::handlers::password_resets::{ResetLink, ResetPassword};
use crate::models::User;

pub async fn show(
    passwords: Passwords<User>,
    Params(token): Params<String>,
    Query(ResetLink { email }): Query<ResetLink>,
) -> laravel::Result<Envelope<()>> {
    ensure_valid(&passwords, &email, &token).await?;

    Ok(Envelope::message(codes::M_AUTH_VALIDATE_PASSWORD_RESET))
}

pub async fn store(passwords: Passwords<User>, Valid(form): Valid<ResetPassword>) -> laravel::Result<Envelope<()>> {
    ensure_valid(&passwords, &form.email, &form.token).await?;

    passwords.reset(&form.email, &form.token, &form.password).await?;

    Ok(Envelope::message(codes::M_AUTH_UPDATE_PASSWORD))
}

async fn ensure_valid(passwords: &Passwords<User>, email: &str, token: &str) -> laravel::Result<()> {
    if passwords.validate(email, token).await?.is_none() {
        return Err(envelope::fail(400, codes::E_INVALID_TOKEN));
    }

    Ok(())
}
