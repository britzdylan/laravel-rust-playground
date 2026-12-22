use laravel::auth::events::{EmailVerified, PasswordReset};
use laravel::event::{Event, listener};
use laravel::mail;
use laravel::prelude::*;
use laravel_rust_localization::in_locale_of;

use crate::http::handlers::dashboard;
use crate::mail::{PasswordChanged, Welcome};
use crate::models::User;

#[listener]
pub async fn send_welcome_email(event: Event<EmailVerified<User>>) -> laravel::Result<()> {
    let dashboard_url = route!(dashboard::show)?;

    in_locale_of(&event.user, async {
        let welcome = Welcome::new(&event.user.first_name, dashboard_url);

        mail::to(&event.user).queue(welcome).await
    })
    .await?;

    Ok(())
}

#[listener]
pub async fn send_password_changed_email(event: Event<PasswordReset<User>>) -> laravel::Result<()> {
    in_locale_of(&event.user, async {
        let changed = PasswordChanged::new(&event.user.first_name);

        mail::to(&event.user).queue(changed).await
    })
    .await?;

    Ok(())
}
