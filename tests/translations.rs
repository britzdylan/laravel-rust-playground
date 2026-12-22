#[path = "../build/translations.rs"]
mod translation_check;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use app::lang::{date, money, number};
use app::mail::{PasswordChanged, ResetYourPassword, VerifyYourEmail, Welcome};
use app::models::User;
use laravel::mail;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel_rust_localization::{
    Locale, LocalizationConfig, PrefersLocale, Translator, ValidationTranslator, in_locale_of, trans_choice,
};
use serde_json::{Value, json};
use translation_check::{Messages, check, differences, files, form_keys, problems, read_messages};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn language_files() -> PathBuf {
    Path::new(ROOT).join("resources/lang")
}

fn english() -> Messages {
    read_messages(&language_files().join("en.json")).unwrap()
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

    // Each rule that the application lists must show in at least one of these answers.
    for (key, text) in english() {
        let Some((_, after)) = text.as_str().and_then(|text| text.split_once(":attribute")) else {
            continue;
        };
        let words = after.split(':').next().unwrap();

        assert!(
            key == "validation.invalid" || all.iter().any(|(_, message)| message.contains(words)),
            "no form shows `{key}`"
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

    // The last second has its own English sentence.
    let translator = laravel::resolve::<Translator>().await?;
    let templates = laravel::config()
        .section::<LocalizationConfig>()
        .validation_templates
        .clone();
    let one_second = ValidationTranslator::with_templates((*translator).clone(), templates).translate_message(
        "email",
        "Too many login attempts. Please try again in 1 second.",
        &"de".parse().unwrap(),
    );
    assert_eq!(
        one_second.as_deref(),
        Some("[de] Too many login attempts. Please try again in 1 second.")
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
fn no_component_has_fixed_text_in_an_attribute() {
    let found: Vec<String> = files(&Path::new(ROOT).join("resources/js"))
        .iter()
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "ts" || extension == "tsx")
        })
        .flat_map(|path| {
            let name = path.strip_prefix(ROOT).unwrap().display().to_string();

            fixed_attributes(&name, &fs::read_to_string(path).unwrap())
        })
        .collect();

    assert_eq!(found, Vec::<String>::new());
}

/// The build passes when the search finds no form, so this shows that it does find them.
#[test]
fn the_form_check_finds_the_forms_of_the_application() {
    let keys: Vec<String> = files(&Path::new(ROOT).join("src"))
        .iter()
        .flat_map(|path| form_keys(&fs::read_to_string(path).unwrap()))
        .collect();

    for key in ["validation.attributes.first_name", "validation.required"] {
        assert!(keys.iter().any(|found| found == key), "no form needs `{key}`");
    }
}

#[test]
fn the_build_check_finds_each_kind_of_missing_translation() {
    let root = std::env::temp_dir().join(format!("translation-check-{}", std::process::id()));
    let write = |file: &str, content: &str| {
        let path = root.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    };
    let english = json!({
        "auth.title": "Title",
        "mail.subject": "Subject",
        "validation.attributes.website": "website",
        "validation.string": "The :attribute field must be a string.",
    });
    write("resources/lang/en.json", &english.to_string());
    write("resources/lang/de.json", &json!({ "auth.title": "Titel" }).to_string());
    write("resources/lang/de/validation.json", "not checked");
    write(
        "src/forms.rs",
        "#[laravel::input]\npub struct Site {\n    #[validate(url)]\n    pub website: String,\n}\n",
    );
    write("resources/js/pages/Page.tsx", "t('mail.subject'); t('auth.nope');");

    assert_eq!(
        check(&root, &["auth"], &[("credentials", "Wrong.")]),
        [
            "resources/lang/de.json: `mail.subject` is missing",
            "resources/lang/de.json: `validation.attributes.website` is missing",
            "resources/lang/de.json: `validation.string` is missing",
            "src/forms.rs: a form needs `validation.url` in en.json",
            "resources/js/pages/Page.tsx: `auth.nope` is not in en.json",
            "resources/js/pages/Page.tsx: add the group of `mail.subject` to PAGE_TEXT_GROUPS",
            "the framework needs `validation.credentials` in en.json",
        ]
    );

    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn the_form_check_reads_fields_types_and_rules() {
    let source = r#"
#[laravel::input]
#[validate(anyone)]
pub struct Site {
    #[validate(required, url, max_length(200))]
    pub website: String,
    #[serde(default)]
    #[validate(
        required,
        integer
    )]
    pub visits: Option<u64>,
}
"#;

    assert_eq!(
        form_keys(source),
        [
            "validation.attributes.website",
            "validation.required",
            "validation.url",
            "validation.max_length",
            "validation.string",
            "validation.attributes.visits",
            "validation.required",
            "validation.integer",
            "validation.integer",
        ]
        .map(str::to_owned)
    );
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
