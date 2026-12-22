use laravel::auth::events::Registered;
use laravel::auth::{Auth, EmailVerification};
use laravel::model::create;

use crate::http::handlers::registrations::Registration;
use crate::models::User;

pub async fn register(
    auth: &Auth<User>,
    verification: &EmailVerification<User>,
    form: &Registration,
    locale: Option<String>,
) -> laravel::Result<User> {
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

    verification.send_link(&user).await?;

    Ok(user)
}
