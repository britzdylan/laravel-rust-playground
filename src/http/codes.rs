//! The `message` codes of the API. A client shows the text of a code, so each code also has its
//! English text in `resources/lang/en.json`, under `codes.<CODE>`.

use std::fmt;

use serde::Serialize;

/// The `message` of an API response. Only this module makes one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Code(&'static str);

impl fmt::Display for Code {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.0)
    }
}

macro_rules! codes {
    ($($name:ident),* $(,)?) => {
        $(pub const $name: Code = Code(stringify!($name));)*

        pub const ALL: &[Code] = &[$($name),*];
    };
}

codes![
    M_AUTH_ACTIVATE_ACCOUNT_REQUEST,
    M_AUTH_EMAIL_ALREADY_VERIFIED,
    M_AUTH_LOGIN,
    M_AUTH_LOGOUT,
    M_AUTH_REGISTER,
    M_AUTH_RESET_PASSWORD_REQUEST,
    M_AUTH_UPDATE_PASSWORD,
    M_AUTH_USER,
    M_AUTH_VALIDATE_PASSWORD_RESET,
    M_READY,
    E_BAD_REQUEST,
    E_FORBIDDEN,
    E_INVALID_CREDENTIALS,
    E_INVALID_TOKEN,
    E_METHOD_NOT_ALLOWED,
    E_NOT_FOUND,
    E_PAYLOAD_TOO_LARGE,
    E_SERVER_ERROR,
    E_TOKEN_MISMATCH,
    E_TOO_MANY_REQUESTS,
    E_UNAUTHENTICATED,
    E_VALIDATION_ERROR,
];
