use laravel::prelude::*;

use crate::http::codes;
use crate::http::envelope::Envelope;
use crate::models::User;

pub async fn show(Authenticated(user): Authenticated<User>) -> Envelope<User> {
    Envelope::ok(codes::M_AUTH_USER, user)
}
