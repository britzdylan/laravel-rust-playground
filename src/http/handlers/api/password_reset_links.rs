use laravel::auth::Passwords;
use laravel::prelude::*;

use crate::http::envelope::Envelope;
use crate::http::handlers::password_reset_links::ForgotPassword;
use crate::models::User;

pub async fn store(passwords: Passwords<User>, Valid(form): Valid<ForgotPassword>) -> laravel::Result<Envelope<()>> {
    passwords.send_reset_link(&form.email).await?;

    Ok(Envelope::message("M_AUTH_RESET_PASSWORD_REQUEST"))
}
