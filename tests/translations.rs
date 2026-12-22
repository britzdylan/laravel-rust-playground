use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use app::http::middleware::PAGE_TEXT_GROUPS;
use app::lang::{date, money, number};
use app::mail::{PasswordChanged, ResetYourPassword, VerifyYourEmail, Welcome};
use app::models::User;
use laravel::mail;
use laravel::testing::prelude::*;
use laravel_rust_localization::{Locale, LocalizationConfig, PrefersLocale, in_locale_of, trans_choice};
use serde_json::{Value, json};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

type Messages = BTreeMap<String, Value>;

fn language_files() -> PathBuf {
    Path::new(ROOT).join("resources/lang")
}

fn read_messages(path: &Path) -> Messages {
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

fn english() -> Messages {
    read_messages(&language_files().join("en.json"))
}

fn messages(value: Value) -> Messages {
    serde_json::from_value(value).unwrap()
}

/// A text, or each form of a plural text, with `[de]` before it.
fn marked(message: &Value) -> Value {
    match message {
        Value::String(text) => json!(format!("[de] {text}")),
        Value::Object(forms) => forms.iter().map(|(form, text)| (form.clone(), marked(text))).collect(),
        other => other.clone(),
    }
}

/// The English texts plus a German language made from them, so that a text that stays English is
/// easy to see. Both also have a plural text for the format test.
fn german_files() -> &'static Path {
    static DIRECTORY: OnceLock<PathBuf> = OnceLock::new();

    DIRECTORY.get_or_init(|| {
        let directory = std::env::temp_dir().join(format!("translations-{}", std::process::id()));
        let mut source = english();
        let mut german: Messages = source
            .iter()
            .map(|(key, message)| (key.clone(), marked(message)))
            .collect();

        source.extend(messages(
            json!({ "test.members": { "one": ":count member of :team", "other": ":count members of :team" } }),
        ));
        german.extend(messages(json!({
            "format.money": ":amount :currency",
            "test.members": { "one": ":count Mitglied in :team", "other": ":count Mitglieder in :team" },
        })));

        fs::create_dir_all(&directory).unwrap();
        fs::write(directory.join("en.json"), json!(source).to_string()).unwrap();
        fs::write(directory.join("de.json"), json!(german).to_string()).unwrap();

        directory
    })
}

fn with_german() -> Application {
    app::testing::configure()
        .with_config(|config, _| {
            config.section_mut::<LocalizationConfig>().lang_path = german_files().to_owned();
        })
        .create()
}

fn without_language_files() -> Application {
    app::testing::configure()
        .with_config(|config, _| {
            config.section_mut::<LocalizationConfig>().lang_path = "no-such-folder".into();
        })
        .create()
}

#[laravel::test(app = without_language_files)]
#[should_panic(expected = "en.json is missing")]
async fn the_application_does_not_start_without_english(app: Application) {
    app.get("/login").await;
}

struct Reader(&'static str);

impl PrefersLocale for Reader {
    fn preferred_locale(&self) -> Option<Locale> {
        self.0.parse().ok()
    }
}

#[laravel::test(app = with_german)]
async fn a_page_and_a_server_message_use_a_second_language(app: Application) {
    app.get("/login")
        .header("accept-language", "de-DE,de;q=0.9,en;q=0.8")
        .await
        .assert_see(r#"<html lang="de" dir="ltr">"#)
        .assert_inertia()
        .component("auth/Login")
        .equals("locale", "de")
        .satisfies("translations", |texts: Value| {
            texts["auth"]["login"]["title"] == "[de] Log in"
        });

    app.post("/forgot-password")
        .header("accept-language", "de")
        .form([("email", "nobody@example.com")])
        .await
        .assert_session_has(
            "status",
            "[de] If that email has an account, we've sent it a password reset link.",
        );
}

#[laravel::test(app = with_german)]
async fn validation_errors_use_the_language(app: Application) {
    app.post("/register")
        .header("accept-language", "de")
        .header("referer", "http://localhost/register")
        .form([("email", "nope")])
        .follow_redirects()
        .await
        .assert_see("Das Feld email muss eine gültige E-Mail-Adresse sein.");

    let api = app
        .post("/api/auth/register")
        .header("accept-language", "de")
        .json(json!({}))
        .await;

    assert_eq!(
        api.json()["errors"]["password"][0],
        "Das Feld password ist erforderlich."
    );
}

#[laravel::test(app = with_german)]
async fn the_browser_language_is_used_when_the_application_has_it(app: Application) {
    for (header, locale) in [
        ("fr, de;q=0.5", "de"),
        ("de;q=0.2, en-GB;q=0.9", "en"),
        ("fr", "en"),
        ("de;q=0", "en"),
    ] {
        app.get("/login")
            .header("accept-language", header)
            .await
            .assert_inertia()
            .equals("locale", locale);
    }
}

#[laravel::test(app = with_german)]
async fn the_user_setting_wins_over_the_browser(app: Application) -> laravel::Result<()> {
    let german = User::factory().state(|user, _| user.locale("de")).create().await?;
    let unsupported = User::factory().state(|user, _| user.locale("fr")).create().await?;

    app.get("/dashboard")
        .acting_as(&german)
        .header("accept-language", "en")
        .await
        .assert_inertia()
        .equals("locale", "de");

    app.get("/dashboard")
        .acting_as(&unsupported)
        .header("accept-language", "de")
        .await
        .assert_inertia()
        .equals("locale", "de");

    Ok(())
}

#[laravel::test(app = with_german)]
async fn registration_stores_the_browser_language(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();

    app.post("/register")
        .header("accept-language", "de")
        .form([
            ("first_name", "Ada"),
            ("last_name", "Lovelace"),
            ("email", "ada@example.com"),
            ("password", "Secret123"),
            ("password_confirmation", "Secret123"),
        ])
        .await
        .assert_redirect();

    let user = User::query()
        .filter(User::email.eq("ada@example.com"))
        .first_or_fail()
        .await?;

    assert_eq!(user.locale.as_deref(), Some("de"));

    Ok(())
}

#[laravel::test(app = with_german)]
async fn queued_email_uses_the_language_in_its_data(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let german = User::factory()
        .unverified()
        .state(|user, _| user.locale("de"))
        .create()
        .await?;
    let unset = User::factory().unverified().create().await?;

    // Each browser asks for the other language. The email must not follow it.
    for (user, browser) in [(&german, "en"), (&unset, "de")] {
        app.post("/verify-email").acting_as(user).await.assert_redirect();
        let link = mail.queued::<VerifyYourEmail>().pop().unwrap().mailable().url.clone();

        app.get(&link)
            .acting_as(user)
            .header("accept-language", browser)
            .await
            .assert_redirect();
    }

    mail.assert_queued_where::<Welcome>(|sent| {
        sent.has_to(&german.email)
            && sent.subject() == "[de] Welcome aboard"
            && sent.html().is_some_and(|html| {
                html.contains("[de] Go to your dashboard") && html.contains("[de] All rights reserved.")
            })
    });
    mail.assert_queued_where::<Welcome>(|sent| sent.has_to(&unset.email) && sent.subject() == "Welcome aboard");

    Ok(())
}

/// The pieces of text that a reader sees in an HTML email, without the ones that no language changes
/// and the ones from the language file.
fn untranslated<'a>(html: &'a str, app_name: &str) -> Vec<&'a str> {
    let body = html.split_once("</style>").map_or(html, |(_, body)| body);

    body.split('<')
        .filter_map(|piece| Some(piece.split_once('>')?.1.trim()))
        .filter(|text| !["", "&nbsp;", app_name].contains(text))
        .filter(|text| !text.contains("[de]") && !text.starts_with("http"))
        .collect()
}

#[laravel::test(app = with_german)]
async fn each_email_shows_only_the_readers_language(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory()
        .unverified()
        .state(|user, _| user.locale("de"))
        .create()
        .await?;

    // The browser asks for English each time. The emails must not follow it.
    app.post("/forgot-password")
        .header("accept-language", "en")
        .form([("email", user.email.as_str())])
        .await;

    let token = mail.queued::<ResetYourPassword>()[0].mailable().token.clone();

    app.post("/reset-password")
        .header("accept-language", "en")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "NewSecret123"),
            ("password_confirmation", "NewSecret123"),
        ])
        .await
        .assert_redirect();

    app.post("/verify-email")
        .acting_as(&user)
        .header("accept-language", "en")
        .await
        .assert_session_has("status", "[de] We've sent you a new verification link.");

    let link = mail.queued::<VerifyYourEmail>()[0].mailable().url.clone();

    app.get(&link)
        .acting_as(&user)
        .header("accept-language", "en")
        .await
        .assert_session_has("status", "[de] Your email is verified.");

    let name = laravel::config().app.name.clone();
    let check = |subject: &str, html: Option<&str>| {
        assert!(subject.starts_with("[de] "), "{subject}");
        assert_eq!(untranslated(html.unwrap(), &name), Vec::<&str>::new(), "{subject}");
    };

    let sent = &mail.queued::<ResetYourPassword>()[0];
    check(sent.subject(), sent.html());
    let sent = &mail.queued::<PasswordChanged>()[0];
    check(sent.subject(), sent.html());
    let sent = &mail.queued::<VerifyYourEmail>()[0];
    check(sent.subject(), sent.html());
    let sent = &mail.queued::<Welcome>()[0];
    check(sent.subject(), sent.html());

    Ok(())
}

#[laravel::test(app = with_german)]
async fn status_messages_and_the_error_page_use_the_language(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await;

    let token = mail.queued::<ResetYourPassword>()[0].mailable().token.clone();

    app.post("/reset-password")
        .header("accept-language", "de")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "NewSecret123"),
            ("password_confirmation", "NewSecret123"),
        ])
        .await
        .assert_session_has("status", "[de] Your password has been reset.");

    app.get(format!("/verify-email/{}/not-the-hash", user.id))
        .acting_as(&user)
        .header("accept-language", "de")
        .await
        .assert_session_has(
            "status",
            "[de] That verification link has expired or is invalid. Please request a new one.",
        );

    app.get("/no-such-page")
        .header("accept-language", "de")
        .await
        .assert_not_found()
        .assert_inertia()
        .component("Error")
        .satisfies("translations", |texts: Value| {
            texts["error"]["not_found"] == "[de] Not Found"
        });

    Ok(())
}

#[laravel::test(app = with_german)]
async fn numbers_dates_money_and_plurals_follow_the_language() {
    let at = "2026-12-22T23:30:00Z".parse().unwrap();
    let formats = async || {
        [
            number(1_234_567),
            date(at),
            money(123_450, "EUR"),
            money(500, "JPY"),
            money(1_500, "KWD"),
            trans_choice("test.members", 1, [("team", "Acme")]),
            trans_choice("test.members", 1_000, [("team", "Acme")]),
        ]
    };

    assert_eq!(
        in_locale_of(&Reader("en"), formats()).await,
        [
            "1,234,567",
            "December 22, 2026",
            "EUR 1,234.50",
            "JPY 500",
            "KWD 1.500",
            "1 member of Acme",
            "1,000 members of Acme",
        ]
    );
    assert_eq!(
        in_locale_of(&Reader("de"), formats()).await,
        [
            "1.234.567",
            "22. Dezember 2026",
            "1.234,50 EUR",
            "500 JPY",
            "1,500 KWD",
            "1 Mitglied in Acme",
            "1.000 Mitglieder in Acme",
        ]
    );
}

#[test]
fn every_language_file_matches_english() {
    let english = english();

    for entry in fs::read_dir(language_files()).unwrap() {
        let path = entry.unwrap().path();

        // A folder holds `validation.json`, which the package checks against its own texts.
        if path.is_dir() {
            continue;
        }

        assert_eq!(
            differences(&english, &read_messages(&path)),
            Vec::<String>::new(),
            "{}",
            path.display()
        );
    }
}

#[test]
fn every_translation_call_has_a_key_and_the_right_parameters() {
    let english = english();
    let mut found = Vec::new();

    for directory in ["src", "resources/js"] {
        for path in files(&Path::new(ROOT).join(directory)) {
            let name = path.strip_prefix(ROOT).unwrap().display().to_string();
            // This file defines the client functions.
            let defines = name == "resources/js/lang.ts";

            if !defines && [".rs", ".ts", ".tsx"].iter().any(|extension| name.ends_with(extension)) {
                let source = fs::read_to_string(&path).unwrap();
                found.extend(problems(&name, &source, &english));

                if !name.ends_with(".rs") {
                    found.extend(unshared(&name, &source));
                    found.extend(fixed_attributes(&name, &source));
                }
            }
        }
    }

    assert_eq!(found, Vec::<String>::new());
}

#[test]
fn the_checks_find_missing_keys_and_wrong_parameters() {
    let english = messages(json!({
        "greeting": "Hello, :name",
        "members": { "one": ":count member", "other": ":count members" },
    }));

    let right = r#"trans_with("greeting", [("name", &user.name)]); trans_choice("members", 2, ());"#;
    assert_eq!(problems("right.rs", right, &english), Vec::<String>::new());

    let wrong = r#"trans("nope"); trans("greeting"); trans_with("greeting", [("name", &n), ("age", &a)]);"#;
    assert_eq!(problems("wrong.rs", wrong, &english).len(), 3);

    let right = "t('greeting', { name: format(user, 'long') }); tc('members', count)";
    assert_eq!(problems("right.tsx", right, &english), Vec::<String>::new());

    let wrong = "t('nope'); t('greeting'); t('greeting', { name, extra: 1 }); t(key); tc('greeting', 1)";
    assert_eq!(problems("wrong.tsx", wrong, &english).len(), 5);

    let fixed = r#"<Head title="Laravel" /><TextField label="Email" name="email" aria-label="Close" />"#;
    assert_eq!(fixed_attributes("fixed.tsx", fixed).len(), 2);

    let other = messages(json!({ "greeting": "Hallo, :vorname", "extra": "Zu viel" }));
    assert_eq!(differences(&english, &other).len(), 3);
}

/// The `:name` placeholders of a text, or of the forms of a plural text.
fn placeholders(message: &Value) -> BTreeSet<&str> {
    match message {
        Value::String(text) => text
            .split(':')
            .skip(1)
            .map(|after| {
                let end = after.find(|c: char| !c.is_ascii_alphanumeric() && c != '_');

                &after[..end.unwrap_or(after.len())]
            })
            .filter(|name| name.starts_with(|c: char| c.is_ascii_lowercase()))
            .collect(),
        Value::Object(forms) => forms.values().flat_map(placeholders).collect(),
        _ => BTreeSet::new(),
    }
}

/// Keys that one file lacks, and texts whose placeholders differ.
fn differences(english: &Messages, other: &Messages) -> Vec<String> {
    english
        .keys()
        .chain(other.keys())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .filter_map(|key| match (english.get(key), other.get(key)) {
            (Some(source), Some(translation)) => (source.is_object() != translation.is_object()
                || placeholders(source) != placeholders(translation))
            .then(|| format!("`{key}` does not match the English text")),
            (Some(_), None) => Some(format!("`{key}` is missing")),
            _ => Some(format!("`{key}` is not in en.json")),
        })
        .collect()
}

/// Translation calls that name a missing key, or pass other parameters than the text has.
fn problems(file: &str, source: &str, english: &Messages) -> Vec<String> {
    // The function, the position of its parameters, and whether it chooses a plural form.
    let functions: &[(&str, Option<usize>, bool)] = if file.ends_with(".rs") {
        &[
            ("trans", None, false),
            ("trans_with", Some(1), false),
            ("trans_choice", Some(2), true),
        ]
    } else {
        &[("t", Some(1), false), ("tc", Some(2), true)]
    };
    let mut found = Vec::new();

    for &(function, position, plural) in functions {
        for arguments in calls(source, function) {
            let Some(key) = arguments.first().and_then(|argument| literal(argument)) else {
                found.push(format!("{file}: `{function}` needs a literal key"));
                continue;
            };
            let Some(message) = english.get(key) else {
                found.push(format!("{file}: `{key}` is not in en.json"));
                continue;
            };

            if message.is_object() != plural {
                found.push(format!("{file}: `{function}` is the wrong function for `{key}`"));
                continue;
            }

            let mut passed = position
                .and_then(|position| arguments.get(position))
                .map_or_else(BTreeSet::new, |list| parameter_names(list));
            let mut expected = placeholders(message);

            if plural {
                passed.remove("count");
                expected.remove("count");
            }

            if passed != expected {
                found.push(format!(
                    "{file}: `{key}` has the parameters {expected:?}, but the call passes {passed:?}"
                ));
            }
        }
    }

    found
}

/// Page calls for a key in a group that pages do not get.
fn unshared(file: &str, source: &str) -> Vec<String> {
    ["t", "tc"]
        .into_iter()
        .flat_map(|function| calls(source, function))
        .filter_map(|arguments| literal(arguments.first()?))
        .filter(|key| !PAGE_TEXT_GROUPS.contains(&key.split('.').next().unwrap_or(key)))
        .map(|key| format!("{file}: add the group of `{key}` to PAGE_TEXT_GROUPS"))
        .collect()
}

/// Attributes with fixed text for a user. The linter covers the text between tags.
fn fixed_attributes(file: &str, source: &str) -> Vec<String> {
    let product_names = ["Laravel"];

    ["alt", "aria-label", "description", "label", "placeholder", "title"]
        .into_iter()
        .flat_map(|attribute| {
            let opening = format!(" {attribute}=\"");

            source
                .match_indices(&opening)
                .filter_map(|(at, _)| source[at + opening.len()..].split('"').next())
                .filter(|value| !value.is_empty() && !product_names.contains(value))
                .map(move |value| format!("{file}: translate {attribute}=\"{value}\""))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// The arguments of each `function(...)` call.
fn calls<'a>(source: &'a str, function: &str) -> Vec<Vec<&'a str>> {
    let opening = format!("{function}(");

    source
        .match_indices(&opening)
        .filter(|(at, _)| !source[..*at].ends_with(|c: char| c.is_alphanumeric() || c == '_'))
        .map(|(at, _)| list_items(&source[at + opening.len()..]))
        .collect()
}

/// Splits a list at its top-level commas, up to the bracket that closes it.
fn list_items(source: &str) -> Vec<&str> {
    let (mut depth, mut start, mut quote, mut escaped) = (0, 0, None, false);
    let mut items = Vec::new();

    for (at, c) in source.char_indices() {
        if let Some(open) = quote {
            if c == open && !escaped {
                quote = None;
            }

            escaped = c == '\\' && !escaped;
            continue;
        }

        match c {
            '\'' | '"' | '`' => quote = Some(c),
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' if depth == 0 => {
                items.push(&source[start..at]);
                break;
            }
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                items.push(&source[start..at]);
                start = at + 1;
            }
            _ => {}
        }
    }

    items
        .into_iter()
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .collect()
}

fn literal(argument: &str) -> Option<&str> {
    ['\'', '"']
        .into_iter()
        .find_map(|quote| argument.strip_prefix(quote)?.strip_suffix(quote))
}

/// The names in `{ a: 1, b }` or in `&[("a", &1), ("b", &b)]`.
fn parameter_names(list: &str) -> BTreeSet<&str> {
    if list == "()" {
        return BTreeSet::new();
    }

    let Some(open) = list.find(['{', '[']) else {
        return BTreeSet::from([list]);
    };

    list_items(&list[open + 1..])
        .into_iter()
        .map(|item| match item.strip_prefix('(') {
            Some(pair) => list_items(pair).first().and_then(|name| literal(name)).unwrap_or(item),
            None => item.split(':').next().unwrap_or(item).trim(),
        })
        .collect()
}

fn files(directory: &Path) -> Vec<PathBuf> {
    fs::read_dir(directory)
        .unwrap()
        .flat_map(|entry| {
            let path = entry.unwrap().path();

            if path.is_dir() { files(&path) } else { vec![path] }
        })
        .collect()
}
