use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::prelude::*;
use laravel_rust_localization::{PrefersLocale, Scope};

use crate::models::User;

/// Runs inside the package's locale middleware, so the user's setting replaces the browser's language.
#[middleware]
pub async fn set_user_locale(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let (Some(user), Some(scope)) = (auth.user().await?, Scope::current()) else {
        return Ok(next.run(request).await);
    };
    let Some(chosen) = user.preferred_locale() else {
        return Ok(next.run(request).await);
    };

    Ok(scope.with_locale(chosen).run(next.run(request)).await)
}
