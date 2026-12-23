use laravel::auth::{Auth, EmailVerification};
use laravel::axum::http::HeaderMap;
use laravel::prelude::*;

use crate::actions;
use crate::http::codes;
use crate::http::envelope::Envelope;
use crate::http::handlers::registrations::Registration;
use crate::lang;
use crate::models::User;

pub async fn store(
    headers: HeaderMap,
    auth: Auth<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<Registration>,
) -> laravel::Result<Envelope<User>> {
    let locale = lang::browser_language(&headers);
    let user = actions::auth::register(&auth, &verification, &form, locale).await?;

    Ok(Envelope::created(codes::M_AUTH_REGISTER, user))
}
