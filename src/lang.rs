//! Languages beyond the framework's `laravel::lang`: what pages get, and formats.

use icu_datetime::input::Date;
use icu_datetime::{DateTimeFormatter, fieldsets};
use icu_decimal::DecimalFormatter;
use icu_decimal::input::Decimal;
use icu_locale_core::Locale as IcuLocale;
use laravel::lang;
use laravel::time::{Timestamp, tz};
use serde_json::{Map, Value};

use crate::http::codes;

/// The English text of each text that a page shows with `t`. Pages get these in the language of the
/// request. The rest, such as validation and email texts, stays on the server.
pub const PAGE_TEXTS: &[&str] = &[
    "Account menu",
    "Already have an account?",
    "Appearance",
    "At least 8 characters, with upper and lowercase letters and a number.",
    "Back to log in",
    "Cancel",
    "Check your inbox",
    "Choose a new password",
    "Choose the theme for this browser.",
    "Close",
    "Close menu",
    "Confirm password",
    "Create account",
    "Create an account",
    "Dark",
    "Dashboard",
    "Deploy now",
    "Dismiss",
    "Displays the mobile sidebar.",
    "Documentation",
    "Email",
    "Enter your email and we'll send you a reset link.",
    "Explore :link",
    "First name",
    "Forbidden",
    "Forgot password?",
    "Forgot your password?",
    "Go to next page",
    "Go to previous page",
    "Hello, :name",
    "Last name",
    "Let's get started",
    "Light",
    "Log in",
    "Log out",
    "Main",
    "More pages",
    "New password",
    "Next",
    "No account yet?",
    "Not Found",
    "Notifications",
    "Page :page",
    "Page :page of :pages",
    "Page Expired",
    "Pagination",
    "Password",
    "Previous",
    "Read the :link",
    "Remember me",
    "Request a new link",
    "Resend verification email",
    "Reset links work once and expire after an hour. Request a new one to continue.",
    "Reset password",
    "Send reset link",
    "Server Error",
    "Service Unavailable",
    "Settings",
    "Sidebar",
    "Sign up",
    "Skip to content",
    "Something went wrong.",
    "System",
    "Theme",
    "This link has expired",
    "Toggle Sidebar",
    "Too Many Requests",
    "Try again",
    "We could not load this.",
    "We sent a verification link to :email. Open it to finish setting up your account.",
    "We'll email you a link to verify your address.",
    "Welcome back. Enter your email and password.",
    "With so many options available to you, we suggest you start with the following:",
    "You'll be signed out on every device.",
    "You're signed in as :email.",
];

/// The translations of `PAGE_TEXTS` in the language of the request, by their English text. A page
/// shows a text without one as written, so English pages do not get each text twice.
pub fn page_texts() -> Map<String, Value> {
    PAGE_TEXTS
        .iter()
        .map(|&text| (text, lang::get!(text)))
        .filter(|(text, translation)| text != translation)
        .map(|(text, translation)| (text.to_owned(), Value::from(translation)))
        .collect()
}

/// The text of each API `message` code in the language of the request, by the code.
pub fn code_texts() -> Map<String, Value> {
    codes::ALL
        .iter()
        .map(|code| (code.name().to_owned(), Value::from(lang::get!(code.text()))))
        .collect()
}

/// Whether the application has the language: the default one, or one with a file in `lang/`.
pub fn is_supported(locale: &str) -> bool {
    let app = &laravel::config().app;

    locale == app.locale || app.base_path.join("lang").join(format!("{locale}.json")).is_file()
}

/// The language to keep on a new account: the one of the request, unless it is the default one,
/// so that a person who did not choose a language keeps getting the one that their browser asks for.
pub fn account_locale() -> Option<String> {
    Some(lang::locale()).filter(|locale| *locale != laravel::config().app.locale)
}

/// The direction that the language is written in.
pub fn direction() -> &'static str {
    let locale = lang::locale();
    let language = locale.split(['_', '-']).next().unwrap_or_default();

    match language {
        "ar" | "arc" | "ckb" | "dv" | "fa" | "he" | "ks" | "ps" | "sd" | "ug" | "ur" | "yi" => "rtl",
        _ => "ltr",
    }
}

pub fn number(value: impl Into<Decimal>) -> String {
    let value = value.into();

    DecimalFormatter::try_new(icu_locale().into(), Default::default())
        .map_or_else(|_| value.to_string(), |formatter| formatter.format(&value).to_string())
}

/// The calendar date in UTC, such as "December 22, 2026".
pub fn date(at: Timestamp) -> String {
    let date = at.to_zoned_datetime(tz::TimeZone::UTC).date();
    let iso = Date::try_new_iso(date.year().into(), date.month() as u8, date.day() as u8);
    let formatter = DateTimeFormatter::try_new(icu_locale().into(), fieldsets::YMD::long());

    match (iso, formatter) {
        (Ok(iso), Ok(formatter)) => formatter.format(&iso).to_string(),
        _ => date.to_string(),
    }
}

/// An amount in the currency's smallest unit, such as cents for EUR.
pub fn money(minor_units: i64, currency: &str) -> String {
    let digits = minor_unit_digits(currency);
    let mut amount = Decimal::from(minor_units);
    amount.multiply_pow10(-digits);
    amount.pad_end(-digits);

    lang::get!(":currency :amount", currency = currency, amount = number(amount))
}

fn icu_locale() -> IcuLocale {
    lang::locale().replace('_', "-").parse().unwrap_or(IcuLocale::UNKNOWN)
}

/// The decimal places of a currency in ISO 4217, which payment providers use for amounts.
fn minor_unit_digits(currency: &str) -> i16 {
    match currency {
        "BIF" | "CLP" | "DJF" | "GNF" | "ISK" | "JPY" | "KMF" | "KRW" | "PYG" | "RWF" | "UGX" | "UYI" | "VND"
        | "VUV" | "XAF" | "XOF" | "XPF" => 0,
        "BHD" | "IQD" | "JOD" | "KWD" | "LYD" | "OMR" | "TND" => 3,
        _ => 2,
    }
}
