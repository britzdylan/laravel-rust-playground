use laravel::auth::events::{EmailVerified, PasswordReset};
use laravel::event::{Event, listener};
use laravel::mail;
use laravel::prelude::*;

use crate::http::handlers::dashboard;
use crate::mail::{PasswordChanged, Welcome};
use crate::models::User;

#[listener]
pub async fn send_welcome_email(event: Event<EmailVerified<User>>) -> laravel::Result<()> {
    let dashboard_url = route!(dashboard::show)?;

    let welcome = Welcome {
        first_name: event.user.first_name.clone(),
        dashboard_url,
    };

    mail::to(&event.user).queue(welcome).await?;

    Ok(())
}

#[listener]
pub async fn send_password_changed_email(event: Event<PasswordReset<User>>) -> laravel::Result<()> {
    let changed = PasswordChanged {
        first_name: event.user.first_name.clone(),
    };

    mail::to(&event.user).queue(changed).await?;

    Ok(())
}
