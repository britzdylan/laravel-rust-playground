use laravel::auth::events::Registered;
use laravel::auth::{Auth, EmailVerification, MustVerifyEmail, Passwords};
use laravel::mail;
use laravel::model::create;
use laravel::prelude::*;
use laravel_rust_localization::in_locale_of;

use crate::http::handlers::password_resets;
use crate::http::handlers::registrations::Registration;
use crate::http::limits;
use crate::mail::{ResetYourPassword, VerifyYourEmail};
use crate::models::User;

pub async fn register(
    auth: &Auth<User>,
    verification: &EmailVerification<User>,
    form: &Registration,
    locale: Option<String>,
) -> laravel::Result<User> {
    // Before the account exists, so that a refused request leaves nothing behind.
    limits::email_to(&form.email).await?;

    let user = create!(User {
        first_name: &form.first_name,
        last_name: &form.last_name,
        email: &form.email,
        password: &form.password,
        locale: locale,
    })
    .await?;

    laravel::event::dispatch(Registered { user: user.clone() }).await?;

    auth.login(&user).await?;

    queue_verification_link(verification, &user).await?;

    Ok(user)
}

// The framework's `send_link` and `send_reset_link` queue English emails, so the application sends
// its own, in the language of the user who receives them.

pub async fn send_verification_link(verification: &EmailVerification<User>, user: &User) -> laravel::Result<()> {
    if user.has_verified_email() {
        return Ok(());
    }

    limits::email_to(&user.email).await?;

    queue_verification_link(verification, user).await
}

async fn queue_verification_link(verification: &EmailVerification<User>, user: &User) -> laravel::Result<()> {
    let url = verification.url(user)?;

    in_locale_of(user, async { mail::to(user).queue(VerifyYourEmail::new(url)).await }).await
}

pub async fn send_reset_link(passwords: &Passwords<User>, email: &str) -> laravel::Result<()> {
    // Before the account is looked up, so that a known and an unknown address get the same answer.
    limits::email_to(email).await?;

    passwords
        .send_reset_link_with(email, async |user, token| {
            let url = route!(password_resets::create, token = &token, email = email)?;

            in_locale_of(&user, async {
                mail::to(&user).queue(ResetYourPassword::new(url, token)).await
            })
            .await
        })
        .await
}
