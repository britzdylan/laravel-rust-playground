use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::lang;
use laravel::prelude::*;

use crate::lang::is_supported;
use crate::models::User;

/// The language of the user's setting, or else the one that the browser asks for.
#[middleware]
pub async fn localize(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let chosen = auth
        .user()
        .await?
        .and_then(|user| user.locale)
        .filter(|locale| is_supported(locale));

    lang::set_locale(chosen.unwrap_or_else(|| request.preferred_locale()));

    Ok(next.run(request).await)
}
