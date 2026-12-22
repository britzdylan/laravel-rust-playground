//! Text for pages, emails and messages, from the language files in `resources/lang`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{Display, Write};
use std::path::Path;
use std::sync::Arc;

use icu_datetime::input::Date;
use icu_datetime::{DateTimeFormatter, fieldsets};
use icu_decimal::DecimalFormatter;
use icu_decimal::input::Decimal;
use icu_locale_core::Locale;
use icu_plurals::{PluralCategory, PluralRules};
use laravel::auth::Auth;
use laravel::axum::extract::FromRequestParts;
use laravel::axum::http::HeaderMap;
use laravel::axum::http::header::ACCEPT_LANGUAGE;
use laravel::axum::http::request::Parts;
use laravel::time::{Timestamp, tz};
use serde::{Deserialize, Serialize};

use crate::models::User;

/// The language that text is written in first. Other languages fall back to it key by key.
pub const SOURCE: &str = "en";

pub type Messages = BTreeMap<String, Message>;
pub type Params<'a> = &'a [(&'a str, &'a dyn Display)];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Message {
    Text(String),
    /// The text for each CLDR plural category, such as `one` and `other`.
    Plural(BTreeMap<String, String>),
}

impl Message {
    pub fn placeholders(&self) -> BTreeSet<&str> {
        let texts: Vec<&String> = match self {
            Self::Text(text) => vec![text],
            Self::Plural(forms) => forms.values().collect(),
        };

        texts
            .into_iter()
            .flat_map(|text| parts(text).filter_map(|(_, name)| name))
            .collect()
    }
}

#[derive(Debug, Clone)]
pub struct Languages {
    default: String,
    messages: BTreeMap<String, Arc<Messages>>,
}

impl Languages {
    /// Reads each `<code>.json` file in the directory.
    pub fn load(directory: impl AsRef<Path>, default: &str) -> laravel::Result<Self> {
        let directory = directory.as_ref();
        let entries = std::fs::read_dir(directory)
            .map_err(|error| laravel::Error::msg(format!("{}: {error}", directory.display())))?;
        let mut files = BTreeMap::new();

        for entry in entries {
            let path = entry?.path();
            let Some(code) = path.file_stem().and_then(|stem| stem.to_str()) else {
                continue;
            };

            if path.extension().is_some_and(|extension| extension == "json") {
                let messages: Messages = serde_json::from_str(&std::fs::read_to_string(&path)?)
                    .map_err(|error| laravel::Error::msg(format!("{}: {error}", path.display())))?;

                files.insert(code.to_owned(), messages);
            }
        }

        let source = files
            .remove(SOURCE)
            .ok_or_else(|| laravel::Error::msg(format!("the language file {SOURCE}.json is missing")))?;

        let mut languages = Self {
            default: default.to_owned(),
            messages: BTreeMap::from([(SOURCE.to_owned(), Arc::new(source))]),
        };

        for (code, messages) in files {
            languages = languages.with(&code, messages);
        }

        if !languages.messages.contains_key(default) {
            return Err(laravel::Error::msg(format!(
                "APP_LOCALE is `{default}`, but there is no {default}.json language file"
            )));
        }

        Ok(languages)
    }

    /// Adds a language, or adds messages to one. A new language starts from the source language.
    pub fn with(mut self, code: &str, messages: Messages) -> Self {
        let mut all = self
            .messages
            .get(code)
            .or_else(|| self.messages.get(SOURCE))
            .map(|messages| Messages::clone(messages))
            .unwrap_or_default();
        all.extend(messages);
        self.messages.insert(code.to_owned(), Arc::new(all));

        self
    }

    /// The translator for a language, or for the default language if the application lacks it.
    pub fn translator(&self, code: Option<&str>) -> Translator {
        let code = code.and_then(|code| self.find(code)).unwrap_or(&self.default);

        Translator {
            locale: code.to_owned(),
            messages: Arc::clone(&self.messages[code]),
        }
    }

    /// The language that best matches an `Accept-Language` header.
    pub fn negotiate(&self, accept_language: &str) -> Option<&str> {
        let mut wanted: Vec<(&str, f32)> = accept_language
            .split(',')
            .filter_map(|part| {
                let mut pieces = part.split(';').map(str::trim);
                let tag = pieces.next()?;
                let quality = match pieces.find_map(|piece| piece.strip_prefix("q=")) {
                    Some(quality) => quality.parse().ok()?,
                    None => 1.0,
                };

                (quality > 0.0).then_some((tag, quality))
            })
            .collect();
        wanted.sort_by(|a, b| b.1.total_cmp(&a.1));

        wanted.iter().find_map(|(tag, _)| self.find(tag))
    }

    fn find(&self, tag: &str) -> Option<&str> {
        let primary = tag.split('-').next().unwrap_or(tag);
        let matching = |wanted: &str| self.messages.keys().find(|code| code.eq_ignore_ascii_case(wanted));

        matching(tag).or_else(|| matching(primary)).map(String::as_str)
    }
}

/// Translates into one language. Queued work makes one from the language in its data.
#[derive(Debug, Clone)]
pub struct Translator {
    locale: String,
    messages: Arc<Messages>,
}

impl Translator {
    pub fn locale(&self) -> &str {
        &self.locale
    }

    pub fn messages(&self) -> &Messages {
        &self.messages
    }

    pub fn trans(&self, key: &str) -> String {
        self.trans_with(key, &[])
    }

    pub fn trans_with(&self, key: &str, params: Params) -> String {
        match self.messages.get(key) {
            Some(Message::Text(text)) => fill(text, params),
            _ => missing(key),
        }
    }

    /// The plural form for `count`. The text gets `:count` without a parameter for it.
    pub fn trans_choice(&self, key: &str, count: u64, params: Params) -> String {
        let Some(Message::Plural(forms)) = self.messages.get(key) else {
            return missing(key);
        };
        let Some(form) = forms.get(self.plural_category(count)).or_else(|| forms.get("other")) else {
            return missing(key);
        };

        let count = self.number(count);
        let mut all: Vec<(&str, &dyn Display)> = vec![("count", &count)];
        all.extend_from_slice(params);

        fill(form, &all)
    }

    pub fn number(&self, value: impl Into<Decimal>) -> String {
        let value = value.into();

        DecimalFormatter::try_new(self.icu_locale().into(), Default::default())
            .map_or_else(|_| value.to_string(), |formatter| formatter.format(&value).to_string())
    }

    /// The calendar date in UTC, such as "December 22, 2026".
    pub fn date(&self, at: Timestamp) -> String {
        let date = at.to_zoned_datetime(tz::TimeZone::UTC).date();
        let iso = Date::try_new_iso(date.year().into(), date.month() as u8, date.day() as u8);
        let formatter = DateTimeFormatter::try_new(self.icu_locale().into(), fieldsets::YMD::long());

        match (iso, formatter) {
            (Ok(iso), Ok(formatter)) => formatter.format(&iso).to_string(),
            _ => date.to_string(),
        }
    }

    /// An amount in the currency's smallest unit, such as cents for EUR.
    pub fn money(&self, minor_units: i64, currency: &str) -> String {
        let digits = minor_unit_digits(currency);
        let mut amount = Decimal::from(minor_units);
        amount.multiply_pow10(-digits);
        amount.pad_end(-digits);
        let amount = self.number(amount);

        self.trans_with("format.money", &[("amount", &amount), ("currency", &currency)])
    }

    fn plural_category(&self, count: u64) -> &'static str {
        let category = PluralRules::try_new_cardinal(self.icu_locale().into())
            .map_or(PluralCategory::Other, |rules| rules.category_for(count));

        match category {
            PluralCategory::Zero => "zero",
            PluralCategory::One => "one",
            PluralCategory::Two => "two",
            PluralCategory::Few => "few",
            PluralCategory::Many => "many",
            PluralCategory::Other => "other",
        }
    }

    fn icu_locale(&self) -> Locale {
        self.locale.parse().unwrap_or(Locale::UNKNOWN)
    }
}

/// Handlers take a `Translator` argument for the language of the request.
impl<S: Send + Sync> FromRequestParts<S> for Translator {
    type Rejection = laravel::Error;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> laravel::Result<Self> {
        let user = Auth::<User>::from_request_parts(parts, state).await?.user().await?;

        for_request(user.as_ref(), &parts.headers).await
    }
}

/// The language the browser asks for, if the application has it.
pub async fn browser_language(headers: &HeaderMap) -> laravel::Result<Option<String>> {
    let languages = laravel::resolve::<Languages>().await?;

    Ok(headers
        .get(ACCEPT_LANGUAGE)
        .and_then(|header| header.to_str().ok())
        .and_then(|header| languages.negotiate(header))
        .map(str::to_owned))
}

/// The translator for a request: the user's language, then the browser's, then the default.
pub async fn for_request(user: Option<&User>, headers: &HeaderMap) -> laravel::Result<Translator> {
    let languages = laravel::resolve::<Languages>().await?;
    let preferred = user
        .and_then(|user| user.locale.clone())
        .filter(|code| languages.find(code).is_some());

    let code = match preferred {
        Some(code) => Some(code),
        None => browser_language(headers).await?,
    };

    Ok(languages.translator(code.as_deref()))
}

/// The translator for work without a request, such as a queued listener or a scheduled task.
pub async fn translator(code: Option<&str>) -> laravel::Result<Translator> {
    Ok(laravel::resolve::<Languages>().await?.translator(code))
}

/// Splits a text into literal parts, each with the `:name` placeholder that follows it.
fn parts(mut text: &str) -> impl Iterator<Item = (&str, Option<&str>)> {
    std::iter::from_fn(move || {
        if text.is_empty() {
            return None;
        }

        for (colon, _) in text.match_indices(':') {
            let after = &text[colon + 1..];

            if after.starts_with(|c: char| c.is_ascii_lowercase()) {
                let end = after
                    .find(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                    .unwrap_or(after.len());
                let part = (&text[..colon], Some(&after[..end]));
                text = &after[end..];

                return Some(part);
            }
        }

        Some((std::mem::take(&mut text), None))
    })
}

fn fill(text: &str, params: Params) -> String {
    let mut filled = String::with_capacity(text.len());

    for (literal, name) in parts(text) {
        filled.push_str(literal);

        if let Some(name) = name {
            match params.iter().find(|(param, _)| *param == name) {
                Some((_, value)) => {
                    let _ = write!(filled, "{value}");
                }
                None => {
                    filled.push(':');
                    filled.push_str(name);
                }
            }
        }
    }

    filled
}

fn missing(key: &str) -> String {
    tracing::warn!(key, "no translation");

    key.to_owned()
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
