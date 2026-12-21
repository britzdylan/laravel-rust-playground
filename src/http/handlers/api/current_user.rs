use laravel::prelude::*;

use crate::http::envelope::Envelope;
use crate::models::User;

pub async fn show(Authenticated(user): Authenticated<User>) -> Envelope<User> {
    Envelope::ok("M_AUTH_USER", user)
}
