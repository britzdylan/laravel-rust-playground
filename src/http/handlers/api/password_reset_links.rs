use laravel::auth::Passwords;
use laravel::prelude::*;

use crate::actions::auth::send_reset_link;
use crate::http::codes;
use crate::http::envelope::Envelope;
use crate::http::handlers::password_reset_links::ForgotPassword;
use crate::models::User;

pub async fn store(passwords: Passwords<User>, Valid(form): Valid<ForgotPassword>) -> laravel::Result<Envelope<()>> {
    send_reset_link(&passwords, &form.email).await?;

    Ok(Envelope::message(codes::M_AUTH_RESET_PASSWORD_REQUEST))
}
