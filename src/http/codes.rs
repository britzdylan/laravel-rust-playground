//! The `message` codes of the API. A client shows the text of a code, so each code also has its
//! English text, which pages get in the language of the request.

use std::fmt;

use serde::{Serialize, Serializer};

/// The `message` of an API response. Only this module makes one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Code(&'static str, &'static str);

impl Code {
    pub fn name(self) -> &'static str {
        self.0
    }

    /// The English text, which `laravel::lang` translates.
    pub fn text(self) -> &'static str {
        self.1
    }
}

impl Serialize for Code {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.0)
    }
}

impl fmt::Display for Code {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.0)
    }
}

macro_rules! codes {
    ($($name:ident => $text:literal),* $(,)?) => {
        $(pub const $name: Code = Code(stringify!($name), $text);)*

        pub const ALL: &[Code] = &[$($name),*];
    };
}

codes![
    M_AUTH_ACTIVATE_ACCOUNT_REQUEST => "We've sent you a new verification link.",
    M_AUTH_EMAIL_ALREADY_VERIFIED => "Your email is already verified.",
    M_AUTH_LOGIN => "You're signed in.",
    M_AUTH_LOGOUT => "You're signed out.",
    M_AUTH_REGISTER => "Your account is created. Check your email.",
    M_AUTH_RESET_PASSWORD_REQUEST => "If that email has an account, we've sent it a password reset link.",
    M_AUTH_UPDATE_PASSWORD => "Your password has been reset.",
    M_AUTH_USER => "These are your account details.",
    M_AUTH_VALIDATE_PASSWORD_RESET => "This password reset link is valid.",
    M_READY => "The application is ready.",
    E_BAD_REQUEST => "The request is not valid.",
    E_FORBIDDEN => "You don't have permission to do this.",
    E_INVALID_CREDENTIALS => "These credentials do not match our records.",
    E_INVALID_TOKEN => "This password reset token is invalid.",
    E_METHOD_NOT_ALLOWED => "This action isn't possible here.",
    E_NOT_FOUND => "We couldn't find this.",
    E_PAYLOAD_TOO_LARGE => "The request is too large.",
    E_SERVER_ERROR => "Something went wrong. Please try again later.",
    E_TOKEN_MISMATCH => "Your page has expired. Please load it again.",
    E_TOO_MANY_REQUESTS => "Too many requests. Please wait a moment and try again.",
    E_UNAUTHENTICATED => "You're not signed in.",
    E_VALIDATION_ERROR => "Please check the fields and try again.",
];
