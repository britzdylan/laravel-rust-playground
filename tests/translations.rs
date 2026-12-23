use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use app::http::codes;
use app::lang::{PAGE_TEXTS, date, money, number};
use app::mail::{PasswordChanged, ResetYourPassword, VerifyYourEmail, Welcome};
use app::models::User;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::{lang, mail};
use serde_json::{Value, json};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

/// The framework's messages that the forms show.
const FORM_MESSAGES: &[&str] = &[
    "The :attribute field must be true or false.",
    "The :attribute field confirmation does not match.",
    "These credentials do not match our records.",
    "The :attribute field must be a valid email address.",
    "The :attribute field must not be greater than :max bytes.",
    "The :attribute field must not be greater than :max characters.",
    "The :attribute field must be at least :min characters.",
    "The :attribute field must contain at least one letter.",
    "The :attribute field must contain at least one uppercase and one lowercase letter.",
    "The :attribute field must contain at least one number.",
    "The :attribute field is required.",
    "This password reset token is invalid.",
    "The :attribute field must be a string.",
    "The :attribute has already been taken.",
];

/// The English texts that shadcn/ui writes in the source of its parts.
const PART_ENGLISH: [&str; 12] = [
    "Close",
    "Dismiss",
    "Previous",
    "Next",
    "More pages",
    "Go to previous page",
    "Go to next page",
    "Toggle Sidebar",
    "Sidebar",
    "Displays the mobile sidebar.",
    "Notifications",
    "Loading",
];

const THROTTLED: &str = "Too many login attempts. Please try again in :seconds seconds.";

/// The names of the fields of the forms.
const FIELDS: &[&str] = &[
    "email",
    "first name",
    "last name",
    "password",
    "per page",
    "remember",
    "search",
    "sort",
    "token",
];

/// A base folder with the application's own files, and with a German language made from the English
/// texts, so that a text that stays English is easy to see.
fn german_base() -> &'static Path {
    static DIRECTORY: OnceLock<PathBuf> = OnceLock::new();

    DIRECTORY.get_or_init(|| {
        let directory = std::env::temp_dir().join(format!("translations-{}", std::process::id()));
        let mut german: BTreeMap<String, Value> = app_texts()
            .into_iter()
            .chain(FORM_MESSAGES.iter().chain(FIELDS).map(|&text| text.to_owned()))
            .map(|text| (text.clone(), json!(format!("[de] {text}"))))
            .collect();
        german.insert(":currency :amount".to_owned(), json!(":amount :currency"));
        german.insert(
            THROTTLED.to_owned(),
            json!({ "one": "[de] one second", "other": format!("[de] {THROTTLED}") }),
        );

        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(directory.join("lang")).unwrap();
        fs::write(directory.join("lang/de.json"), json!(german).to_string()).unwrap();
        for folder in ["public", "resources"] {
            symlink(Path::new(ROOT).join(folder), directory.join(folder)).unwrap();
        }

        directory
    })
}

fn with_german() -> Application {
    app::testing::configure()
        .with_config(|config, _| {
            config.app.base_path = german_base().to_owned();
        })
        .create()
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
        .satisfies("translations", |texts: Value| texts["Log in"] == "[de] Log in");

    app.post("/forgot-password")
        .header("accept-language", "de")
        .form([("email", "nobody@example.com")])
        .await
        .assert_session_has(
            "status",
            "[de] If that email has an account, we've sent it a password reset link.",
        );
}

/// A form's web path, its API path, and the input that both get.
type FormCase<'a> = (&'a str, &'a str, &'a [(&'a str, &'a str)]);

/// The messages of each field, from the JSON body or from the session of a web form.
fn field_errors(response: &TestResponse) -> Value {
    match response.session("errors") {
        Some(forms) => forms["default"].clone(),
        None => response.json()["errors"].clone(),
    }
}

/// Each message as `(field, message)`.
fn messages_of(errors: &Value) -> Vec<(String, String)> {
    errors
        .as_object()
        .into_iter()
        .flatten()
        .flat_map(|(field, messages)| {
            let messages = messages.as_array().into_iter().flatten();

            messages.map(|message| (field.clone(), message.as_str().unwrap().to_owned()))
        })
        .collect()
}

#[laravel::test(app = with_german)]
async fn each_field_error_of_each_form_uses_the_language(app: Application) -> laravel::Result<()> {
    let taken = User::factory().create().await?;
    let long = "a".repeat(300);
    let cases: [FormCase; 9] = [
        ("/register", "/api/auth/register", &[]),
        (
            "/register",
            "/api/auth/register",
            &[
                ("first_name", &long),
                ("last_name", &long),
                ("email", &taken.email),
                ("password", "x"),
                ("password_confirmation", "y"),
            ],
        ),
        (
            "/register",
            "/api/auth/register",
            &[
                ("email", "nope"),
                ("password", "1234567890"),
                ("password_confirmation", "1234567890"),
            ],
        ),
        ("/login", "/api/auth/login", &[]),
        ("/login", "/api/auth/login", &[("email", "nope")]),
        ("/forgot-password", "/api/auth/forgot-password", &[]),
        ("/forgot-password", "/api/auth/forgot-password", &[("email", &long)]),
        ("/reset-password", "/api/auth/reset-password", &[]),
        ("/reset-password", "/api/auth/reset-password", &[("password", &long)]),
    ];
    let mut all = Vec::new();

    for (web, api, input) in cases {
        let body: BTreeMap<&str, &str> = input.iter().copied().collect();
        let page = app.post(web).header("accept-language", "de").form(input.to_vec()).await;
        let json = app.post(api).header("accept-language", "de").json(&body).await;

        let errors = field_errors(&page);
        assert_eq!(errors, field_errors(&json), "{web} and {api} differ");
        assert!(!messages_of(&errors).is_empty(), "{web} has no errors");
        all.extend(messages_of(&errors));
    }

    // A browser form sends only text, so wrong types come from the API.
    let wrong_types = app
        .post("/api/auth/login")
        .header("accept-language", "de")
        .json(json!({ "email": 5, "password": true, "remember": "maybe" }))
        .await;
    all.extend(messages_of(&field_errors(&wrong_types)));

    for (field, message) in &all {
        let name = format!("[de] {}", field.replace('_', " "));

        assert!(
            message.starts_with("[de] ") && message.contains(&name),
            "{field}: {message}"
        );
    }

    // Each message of the list must show in at least one of these answers.
    for text in FORM_MESSAGES.iter().filter(|text| text.contains(":attribute")) {
        let after = text.split_once(":attribute").unwrap().1;
        let words = after.split(':').next().unwrap();

        assert!(
            all.iter().any(|(_, message)| message.contains(words)),
            "no form shows `{text}`"
        );
    }

    Ok(())
}

#[laravel::test(app = with_german)]
async fn sign_in_and_reset_errors_use_the_language(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let sign_in = async || {
        let response = app
            .post("/login")
            .header("accept-language", "de")
            .form([("email", user.email.as_str()), ("password", "wrong")])
            .await;

        messages_of(&field_errors(&response)).remove(0).1
    };

    assert_eq!(sign_in().await, "[de] These credentials do not match our records.");

    for _ in 0..4 {
        sign_in().await;
    }

    let throttled = sign_in().await;
    assert!(
        throttled.starts_with("[de] Too many login attempts. Please try again in "),
        "{throttled}"
    );

    let reset = app
        .post("/reset-password")
        .header("accept-language", "de")
        .form([
            ("token", "not-a-token"),
            ("email", user.email.as_str()),
            ("password", "NewSecret123"),
            ("password_confirmation", "NewSecret123"),
        ])
        .await;
    assert_eq!(
        field_errors(&reset),
        json!({ "email": ["[de] This password reset token is invalid."] })
    );

    Ok(())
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
        .satisfies("translations", |texts: Value| texts["Not Found"] == "[de] Not Found");

    Ok(())
}

#[laravel::test(app = with_german)]
async fn a_page_behind_sign_in_gets_the_texts_of_the_parts_in_the_language(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .header("accept-language", "de")
        .await
        .assert_inertia()
        .component("Dashboard")
        .satisfies("translations", |texts: Value| {
            for text in [
                "Sidebar",
                "Toggle Sidebar",
                "Notifications",
                "Close",
                "Dismiss",
                "Close menu",
            ] {
                assert_eq!(texts[text], format!("[de] {text}"));
            }

            true
        });

    Ok(())
}

#[laravel::test(app = with_german)]
async fn numbers_dates_and_money_follow_the_language() {
    let at = "2026-12-22T23:30:00Z".parse().unwrap();
    let formats = || {
        [
            number(1_234_567),
            date(at),
            money(123_450, "EUR"),
            money(500, "JPY"),
            money(1_500, "KWD"),
        ]
    };

    lang::set_locale("en");
    assert_eq!(
        formats(),
        ["1,234,567", "December 22, 2026", "EUR 1,234.50", "JPY 500", "KWD 1.500"]
    );

    lang::set_locale("de");
    assert_eq!(
        formats(),
        ["1.234.567", "22. Dezember 2026", "1.234,50 EUR", "500 JPY", "1,500 KWD"]
    );
}

#[test]
fn every_language_file_translates_each_text() {
    for path in files(&Path::new(ROOT).join("lang")) {
        if path.extension().is_none_or(|extension| extension != "json") {
            continue;
        }

        let texts: BTreeMap<String, Value> = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();

        assert_eq!(
            untranslated_texts(&app_texts(), &texts),
            Vec::<String>::new(),
            "{}",
            path.display()
        );
    }
}

#[test]
fn every_translation_call_has_a_literal_text_and_the_right_parameters() {
    let mut found = Vec::new();

    for (name, source) in sources() {
        found.extend(problems(&name, &source));

        if name.ends_with(".tsx") {
            found.extend(fixed_attributes(&name, &source));
        }
    }

    assert_eq!(found, Vec::<String>::new());
}

#[test]
fn pages_get_exactly_the_texts_that_they_show() {
    let shown: BTreeSet<String> = sources()
        .iter()
        .filter(|(name, _)| name.starts_with("resources/js"))
        .flat_map(|(name, source)| texts_of(name, source))
        .collect();
    let shared: BTreeSet<String> = PAGE_TEXTS.iter().map(|&text| text.to_owned()).collect();

    assert_eq!(shown, shared, "update `PAGE_TEXTS` in src/lang.rs");
}

#[test]
fn no_part_has_a_fixed_english_text() {
    let found: Vec<String> = typescript_files("resources/js/components")
        .flat_map(|path| {
            let name = path.strip_prefix(ROOT).unwrap().display().to_string();

            fixed_part_texts(&name, &fs::read_to_string(path).unwrap())
        })
        .collect();

    assert_eq!(found, Vec::<String>::new());
}

#[test]
fn the_part_check_finds_fixed_texts() {
    let wrong = r#"
        function PaginationPrevious({ text = "Previous" }) {}
        toast.add({ title: 'Loading' });
        <span className="sr-only">Toggle Sidebar</span>
        <SheetTitle>
            Sidebar
        </SheetTitle>
        <Button>{icon} Close</Button>
    "#;
    assert_eq!(fixed_part_texts("wrong.tsx", wrong).len(), 5);

    let right = r#"
        <span className="sr-only">{t('Close')}</span>
        <DialogClose data-slot="dialog-close" />
        export { Sidebar, SidebarTrigger, PaginationNext };
    "#;
    assert_eq!(fixed_part_texts("right.tsx", right), Vec::<String>::new());
}

#[test]
fn the_checks_find_wrong_calls_and_missing_translations() {
    let right = r#"lang::get!("Hello, :name", name = user.name); lang::choice!(2, ":count day", ":count days");"#;
    assert_eq!(problems("right.rs", right), Vec::<String>::new());
    assert_eq!(texts_of("right.rs", right), ["Hello, :name", ":count days"]);

    let wrong = r#"lang::get!(text); lang::get!("Hello, :name"); lang::get!("Hello", name = name);"#;
    assert_eq!(problems("wrong.rs", wrong).len(), 3);

    let right = r#"t('Hello, :name', { name: format(user, 'long') }); t("You're in")"#;
    assert_eq!(problems("right.tsx", right), Vec::<String>::new());

    let wrong = "t(text); t('Hello, :name'); t('Hello, :name', { name, extra: 1 })";
    assert_eq!(problems("wrong.tsx", wrong).len(), 3);

    let right = r#"{{ __("Hello, :name", name=first_name) }}"#;
    assert_eq!(problems("right.html", right), Vec::<String>::new());
    assert_eq!(problems("wrong.html", r#"{{ __("Hello, :name") }}"#).len(), 1);

    let fixed = r#"<Head title="Laravel" /><TextField label="Email" name="email" aria-label="Close" />"#;
    assert_eq!(fixed_attributes("fixed.tsx", fixed).len(), 3);

    let english = ["Hello, :name", "Close", "Save"].map(str::to_owned).into();
    let german = BTreeMap::from([
        ("Hello, :name".to_owned(), json!("Hallo, :vorname")),
        ("Close".to_owned(), json!("")),
    ]);
    assert_eq!(untranslated_texts(&english, &german).len(), 3);
}

/// Each source file that can show a text, by its path in the project. The two files that define the
/// functions for pages take any text.
fn sources() -> Vec<(String, String)> {
    ["src", "resources/js", "resources/views"]
        .into_iter()
        .flat_map(|directory| files(&Path::new(ROOT).join(directory)))
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| ["rs", "ts", "tsx", "html"].iter().any(|known| extension == *known))
        })
        .map(|path| {
            let name = path.strip_prefix(ROOT).unwrap().display().to_string();

            (name, fs::read_to_string(&path).unwrap())
        })
        .filter(|(name, _)| !["src/lang.rs", "resources/js/lang.ts"].contains(&name.as_str()))
        .collect()
}

/// The English text of everything that the application itself shows.
fn app_texts() -> BTreeSet<String> {
    sources()
        .iter()
        .flat_map(|(name, source)| texts_of(name, source))
        .chain(codes::ALL.iter().map(|code| code.text().to_owned()))
        .chain([":currency :amount".to_owned()])
        .collect()
}

/// The translation functions of a kind of file, with the position of the text that is the key.
fn functions(file: &str) -> &'static [(&'static str, usize)] {
    match file.rsplit('.').next() {
        Some("rs") => &[("lang::get!", 0), ("lang::choice!", 2)],
        Some("html") => &[("__", 0), ("trans_choice", 2)],
        _ => &[("t", 0)],
    }
}

/// The texts that a file translates, and the subjects of its mailables.
fn texts_of(file: &str, source: &str) -> Vec<String> {
    let subjects = source
        .match_indices("#[mail(subject = \"")
        .filter_map(|(at, opening)| source[at + opening.len()..].split('"').next());

    functions(file)
        .iter()
        .flat_map(|&(function, key)| {
            calls(source, function)
                .into_iter()
                .filter_map(move |arguments| literal(arguments.get(key)?))
        })
        .chain(subjects)
        .map(str::to_owned)
        .collect()
}

/// Translation calls without a literal text, or with other parameters than the text has.
fn problems(file: &str, source: &str) -> Vec<String> {
    let mut found = Vec::new();

    for &(function, key) in functions(file) {
        for arguments in calls(source, function) {
            let Some(text) = arguments.get(key).and_then(|argument| literal(argument)) else {
                found.push(format!("{file}: `{function}` needs a literal text"));
                continue;
            };
            let passed: BTreeSet<&str> = arguments[key + 1..]
                .iter()
                .flat_map(|list| parameter_names(list))
                .collect();
            let mut expected = placeholders(text);

            // A plural function fills in the count itself.
            if key > 0 {
                expected.remove("count");
            }

            if passed != expected {
                found.push(format!(
                    "{file}: `{text}` has the parameters {expected:?}, but the call passes {passed:?}"
                ));
            }
        }
    }

    found
}

/// Texts that a language file does not translate, or translates with other placeholders.
fn untranslated_texts(english: &BTreeSet<String>, file: &BTreeMap<String, Value>) -> Vec<String> {
    let missing = english
        .iter()
        .filter(|text| !file.contains_key(*text))
        .map(|text| format!("`{text}` is missing"));
    let wrong = file.iter().flat_map(|(text, translation)| {
        let forms: Vec<&str> = match translation {
            Value::Object(forms) => forms.values().filter_map(Value::as_str).collect(),
            other => other.as_str().into_iter().collect(),
        };

        forms.into_iter().filter_map(move |form| {
            if form.is_empty() {
                return Some(format!("`{text}` is empty"));
            }

            // A plural form such as "one day" can leave a placeholder out.
            let (needed, used) = (placeholders(text), placeholders(form));
            let right = if translation.is_object() {
                used.is_subset(&needed)
            } else {
                used == needed
            };

            (!right).then(|| format!("`{text}` has other placeholders"))
        })
    });

    missing.chain(wrong).collect()
}

/// The `:name` placeholders of a text.
fn placeholders(text: &str) -> BTreeSet<&str> {
    text.split(':')
        .skip(1)
        .map(|after| {
            let end = after.find(|c: char| !c.is_ascii_alphanumeric() && c != '_');

            &after[..end.unwrap_or(after.len())]
        })
        .filter(|name| name.starts_with(|c: char| c.is_ascii_lowercase()))
        .collect()
}

/// Attributes with fixed text for a user. The linter covers the text between tags.
fn fixed_attributes(file: &str, source: &str) -> Vec<String> {
    ["alt", "aria-label", "description", "label", "placeholder", "title"]
        .into_iter()
        .flat_map(|attribute| {
            let opening = format!(" {attribute}=\"");

            source
                .match_indices(&opening)
                .filter_map(|(at, _)| source[at + opening.len()..].split('"').next())
                .filter(|value| !value.is_empty())
                .map(move |value| format!("{file}: translate {attribute}=\"{value}\""))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// The `.ts` and `.tsx` files under a folder of the project.
fn typescript_files(folder: &str) -> impl Iterator<Item = PathBuf> {
    files(&Path::new(ROOT).join(folder))
        .into_iter()
        .filter(|path| path.extension().is_some_and(|kind| kind == "ts" || kind == "tsx"))
}

/// Each text of a part that a source has as a whole string literal or as a whole JSX text, without
/// the ones that go through `t`.
fn fixed_part_texts(file: &str, source: &str) -> Vec<String> {
    PART_ENGLISH
        .into_iter()
        .filter(|text| {
            source.match_indices(text).any(|(at, _)| {
                let (before, after) = (&source[..at], &source[at + text.len()..]);
                let literal = ['"', '\'', '`'].into_iter().any(|quote| {
                    before
                        .strip_suffix(quote)
                        .is_some_and(|before| !before.trim_end().ends_with("t("))
                        && after.starts_with(quote)
                });
                // JSX text stands between a tag or an expression and the next one.
                let jsx_text = before.trim_end().ends_with(['>', '}']) && after.trim_start().starts_with(['<', '{']);

                literal || jsx_text
            })
        })
        .map(|text| format!("{file}: translate `{text}`"))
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

/// The names in `{ a: 1, b }`, or in `a = 1`.
fn parameter_names(argument: &str) -> Vec<&str> {
    match argument.strip_prefix('{') {
        Some(list) => list_items(list)
            .into_iter()
            .map(|item| item.split(':').next().unwrap_or(item).trim())
            .collect(),
        None => vec![argument.split('=').next().unwrap_or(argument).trim()],
    }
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
