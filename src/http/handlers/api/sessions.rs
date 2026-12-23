use laravel::auth::Auth;
use laravel::rate_limit;
use laravel::validation::ValidRequest;

use crate::http::codes;
use crate::http::envelope::{self, Envelope};
use crate::http::handlers::sessions::Login;
use crate::http::limits;
use crate::models::User;

pub async fn store(auth: Auth<User>, login: ValidRequest<Login>) -> laravel::Result<Envelope<User>> {
    let key = limits::sign_in_key(&login.email, login.request().ip());

    rate_limit::attempt(&key, limits::SIGN_IN_ATTEMPTS).await??;

    let Some(user) = auth.validate(&login.email, &login.password).await? else {
        return Err(envelope::fail(401, codes::E_INVALID_CREDENTIALS));
    };

    auth.login(&user).remember(login.remember).await?;

    rate_limit::clear(&key).await?;

    Ok(Envelope::ok(codes::M_AUTH_LOGIN, user))
}

pub async fn destroy(auth: Auth<User>) -> laravel::Result<Envelope<()>> {
    auth.logout().await?;

    Ok(Envelope::message(codes::M_AUTH_LOGOUT))
}
