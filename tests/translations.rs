use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use app::lang::{Languages, Message, Messages};
use app::mail::Welcome;
use app::models::User;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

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

/// The application's languages plus a German one made from the English texts, so that a text that
/// stays English is easy to see.
fn with_german() -> Languages {
    let marked = english()
        .into_iter()
        .map(|(key, message)| {
            let message = match message {
                Message::Text(text) => Message::Text(format!("[de] {text}")),
                plural => plural,
            };

            (key, message)
        })
        .collect();

    Languages::load(language_files(), "en").unwrap().with("de", marked)
}

#[laravel::test]
async fn a_page_and_a_server_message_use_a_second_language(app: Application) {
    app.swap(with_german());

    app.get("/login")
        .header("accept-language", "de-DE,de;q=0.9,en;q=0.8")
        .await
        .assert_see(r#"<html lang="de">"#)
        .assert_inertia()
        .component("auth/Login")
        .equals("locale", "de")
        .satisfies("translations", |texts: Value| {
            texts["auth.login.title"] == "[de] Log in"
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

#[laravel::test]
async fn the_browser_language_is_used_when_the_application_has_it(app: Application) {
    app.swap(with_german());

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

#[laravel::test]
async fn the_user_setting_wins_over_the_browser(app: Application) -> laravel::Result<()> {
    app.swap(with_german());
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

#[laravel::test]
async fn registration_stores_the_browser_language(app: Application) -> laravel::Result<()> {
    app.swap(with_german());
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

#[laravel::test]
async fn queued_email_uses_the_language_in_its_data(app: Application) -> laravel::Result<()> {
    app.swap(with_german());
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
        let link = mail.queued::<VerificationEmail>().pop().unwrap().mailable().url.clone();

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

#[test]
fn numbers_dates_money_and_plurals_follow_the_language() {
    let languages = Languages::load(language_files(), "en")
        .unwrap()
        .with(
            "en",
            messages(
                json!({ "test.members": { "one": ":count member of :team", "other": ":count members of :team" } }),
            ),
        )
        .with(
            "de",
            messages(json!({
                "format.money": ":amount :currency",
                "test.members": { "one": ":count Mitglied in :team", "other": ":count Mitglieder in :team" },
            })),
        );
    let english = languages.translator(Some("en"));
    let german = languages.translator(Some("de"));
    let at = "2026-12-22T23:30:00Z".parse().unwrap();

    assert_eq!(english.number(1_234_567), "1,234,567");
    assert_eq!(german.number(1_234_567), "1.234.567");
    assert_eq!(english.date(at), "December 22, 2026");
    assert_eq!(german.date(at), "22. Dezember 2026");
    assert_eq!(english.money(123_450, "EUR"), "EUR 1,234.50");
    assert_eq!(german.money(123_450, "EUR"), "1.234,50 EUR");
    assert_eq!(english.money(500, "JPY"), "JPY 500");
    assert_eq!(english.money(1_500, "KWD"), "KWD 1.500");

    let team: &[(&str, &dyn std::fmt::Display)] = &[("team", &"Acme")];
    assert_eq!(english.trans_choice("test.members", 1, team), "1 member of Acme");
    assert_eq!(german.trans_choice("test.members", 0, team), "0 Mitglieder in Acme");
    assert_eq!(
        english.trans_choice("test.members", 1_000, team),
        "1,000 members of Acme"
    );
}

#[test]
fn the_default_language_must_have_a_file() {
    assert!(Languages::load(language_files(), "zz").is_err());
}

#[test]
fn every_language_file_matches_english() {
    let english = english();

    for entry in fs::read_dir(language_files()).unwrap() {
        let path = entry.unwrap().path();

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
            // These two files define the functions.
            let defines = name == "src/lang.rs" || name == "resources/js/lang.ts";

            if !defines && [".rs", ".ts", ".tsx"].iter().any(|extension| name.ends_with(extension)) {
                found.extend(problems(&name, &fs::read_to_string(&path).unwrap(), &english));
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

    let right = r#"a.trans_with("greeting", &[("name", &user.name)]); a.trans_choice("members", 2, &[]);"#;
    assert_eq!(problems("right.rs", right, &english), Vec::<String>::new());

    let wrong = r#"a.trans("nope"); a.trans("greeting"); a.trans_with("greeting", &[("name", &n), ("age", &a)]);"#;
    assert_eq!(problems("wrong.rs", wrong, &english).len(), 3);

    let right = "t('greeting', { name: format(user, 'long') }); tc('members', count)";
    assert_eq!(problems("right.tsx", right, &english), Vec::<String>::new());

    let wrong = "t('nope'); t('greeting'); t('greeting', { name, extra: 1 }); t(key); tc('greeting', 1)";
    assert_eq!(problems("wrong.tsx", wrong, &english).len(), 5);

    let other = messages(json!({ "greeting": "Hallo, :vorname", "extra": "Zu viel" }));
    assert_eq!(differences(&english, &other).len(), 3);
}

/// Keys that one file lacks, and texts whose placeholders differ.
fn differences(english: &Messages, other: &Messages) -> Vec<String> {
    english
        .keys()
        .chain(other.keys())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .filter_map(|key| match (english.get(key), other.get(key)) {
            (Some(source), Some(translation)) => {
                let same_kind = matches!(source, Message::Text(_)) == matches!(translation, Message::Text(_));
                let has_other = !matches!(translation, Message::Plural(forms) if !forms.contains_key("other"));

                (!same_kind || !has_other || source.placeholders() != translation.placeholders())
                    .then(|| format!("`{key}` does not match the English text"))
            }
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

            if matches!(message, Message::Plural(_)) != plural {
                found.push(format!("{file}: `{function}` is the wrong function for `{key}`"));
                continue;
            }

            let mut passed = position
                .and_then(|position| arguments.get(position))
                .map_or_else(BTreeSet::new, |list| parameter_names(list));
            let mut expected = message.placeholders();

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
