//! Every rate limit of the application. A web route and the API route for one action use the same
//! limit, so they share one count.

use std::net::IpAddr;

use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};

/// The failed sign-ins for one email address from one IP address. A sign-in clears the count.
pub const SIGN_IN_ATTEMPTS: Limit = Limit::per_minute(5);

/// The key of that count. `Auth::attempt(..).throttle(..)` on the web route makes the same one.
pub fn sign_in_key(email: &str, ip: IpAddr) -> String {
    format!("login:{}|{ip}", email.trim().ascii().to_lowercase())
}

/// Count an email that `address` asks for: 3 at once, then 1 each 15 minutes, from any client.
pub async fn email_to(address: &str) -> laravel::Result<()> {
    // The limiter refills bit by bit, so 3 per 15 minutes would let a 4th through after 5.
    let limit = Limit::per(3, 45.minutes());

    rate_limit::attempt(&format!("email:{}", address.to_lowercase()), limit).await??;

    Ok(())
}

/// Every request of one signed-in user.
pub fn signed_in() -> Throttle {
    per_minute(120, "signed-in")
}

/// Sign-ins from one client, so that it cannot try one password on many addresses.
pub fn sign_ins() -> Throttle {
    per_minute(20, "sign-in")
}

pub fn registrations() -> Throttle {
    per_minute(6, "register")
}

pub fn password_reset_links() -> Throttle {
    per_minute(6, "password-reset-links")
}

pub fn password_reset_checks() -> Throttle {
    per_minute(6, "password-reset-checks")
}

pub fn password_resets() -> Throttle {
    per_minute(6, "password-resets")
}

pub fn verification_resends() -> Throttle {
    per_minute(6, "verification-resend")
}

pub fn verifications() -> Throttle {
    per_minute(6, "verification-verify")
}

fn per_minute(max: u32, bucket: &str) -> Throttle {
    Throttle::per_minute(max).bucket(bucket)
}
