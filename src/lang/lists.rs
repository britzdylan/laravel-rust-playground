//! Read by the application and by `build.rs`.

/// Pages get only these groups of the language file. The rest, such as validation and email texts,
/// stays on the server.
pub const PAGE_TEXT_GROUPS: &[&str] = &["auth", "dashboard", "error", "welcome"];

/// The field errors that the framework writes and that are not validation rules, as
/// `(rule name, English text)`. The package finds them by this text, and translates them with
/// `validation.<rule name>`.
pub const FRAMEWORK_ERRORS: [(&str, &str); 4] = [
    ("credentials", "These credentials do not match our records."),
    (
        "login_throttled",
        "Too many login attempts. Please try again in :seconds seconds.",
    ),
    (
        "login_throttled_second",
        "Too many login attempts. Please try again in :seconds second.",
    ),
    ("reset_token", "This password reset token is invalid."),
];
