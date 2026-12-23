use laravel::auth::{EmailVerification, MustVerifyEmail};
use laravel::prelude::*;

use crate::actions::auth::send_verification_link;
use crate::http::codes;
use crate::http::envelope::Envelope;
use crate::models::User;

pub async fn store(
    Authenticated(user): Authenticated<User>,
    verification: EmailVerification<User>,
) -> laravel::Result<Envelope<()>> {
    if user.has_verified_email() {
        return Ok(Envelope::message(codes::M_AUTH_EMAIL_ALREADY_VERIFIED));
    }

    send_verification_link(&verification, &user).await?;

    Ok(Envelope::message(codes::M_AUTH_ACTIVATE_ACCOUNT_REQUEST))
}
