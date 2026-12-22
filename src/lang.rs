//! What `laravel-rust-localization` leaves to the application: the user's language, and formats.
//! Text comes from the package's `trans`, `trans_with` and `trans_choice`.

use icu_datetime::input::Date;
use icu_datetime::{DateTimeFormatter, fieldsets};
use icu_decimal::DecimalFormatter;
use icu_decimal::input::Decimal;
use icu_locale_core::Locale as IcuLocale;
use laravel::axum::http::HeaderMap;
use laravel::axum::http::header::ACCEPT_LANGUAGE;
use laravel::time::{Timestamp, tz};
use laravel_rust_localization::{Locale, PrefersLocale, Scope, negotiate, trans_with};

use crate::models::User;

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

impl PrefersLocale for User {
    fn preferred_locale(&self) -> Option<Locale> {
        self.locale.as_deref()?.parse().ok()
    }
}

/// The language the browser asks for, if the application has it.
pub fn browser_language(headers: &HeaderMap) -> Option<String> {
    let header = headers.get(ACCEPT_LANGUAGE)?.to_str().ok()?;

    Some(negotiate(header, Scope::current()?.supported()?)?.tag())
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

    trans_with(
        "format.money",
        [("amount", number(amount)), ("currency", currency.to_owned())],
    )
}

fn icu_locale() -> IcuLocale {
    laravel_rust_localization::locale()
        .tag()
        .parse()
        .unwrap_or(IcuLocale::UNKNOWN)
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
