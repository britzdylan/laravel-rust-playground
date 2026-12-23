use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use app::http::codes;
use app::http::middleware::PAGE_TEXT_GROUPS;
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

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

/// The keys of the texts that the parts of shadcn/ui on the pages behind sign-in need.
const PART_KEYS: [&str; 5] = [
    "ui.sidebar.title",
    "ui.sidebar.toggle",
    "ui.notifications",
    "ui.close",
    "ui.dismiss",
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
async fn a_page_behind_sign_in_gets_the_texts_of_the_parts_in_the_language(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let english = english();

    app.get("/dashboard")
        .acting_as(&user)
        .header("accept-language", "de")
        .await
        .assert_inertia()
        .component("Dashboard")
        .satisfies("translations", |texts: Value| {
            for key in PART_KEYS.into_iter().chain(["layout.close_menu"]) {
                let path = format!("/{}", key.replace('.', "/"));

                assert_eq!(texts.pointer(&path), Some(&marked(&english[key])), "{key}");
            }

            true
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
fn every_api_code_has_a_text() {
    let codes: BTreeSet<String> = codes::ALL.iter().map(|code| format!("codes.{code}")).collect();
    let texts: BTreeSet<String> = english().into_keys().filter(|key| key.starts_with("codes.")).collect();

    assert_eq!(codes, texts);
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
fn every_rule_and_field_of_a_form_has_a_text() {
    let english = english();
    let needed: BTreeSet<String> = files(&Path::new(ROOT).join("src"))
        .iter()
        .flat_map(|path| form_keys(&fs::read_to_string(path).unwrap()))
        .collect();
    let missing: Vec<&String> = needed.iter().filter(|key| !english.contains_key(*key)).collect();

    assert!(needed.contains("validation.required"), "no form was found");
    assert_eq!(missing, Vec::<&String>::new(), "add these texts to en.json");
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
fn the_parts_take_their_texts_from_the_language_file() {
    let sources: Vec<String> = typescript_files("resources/js")
        .map(|path| fs::read_to_string(path).unwrap())
        .collect();
    let called: BTreeSet<&str> = sources
        .iter()
        .flat_map(|source| calls(source, "t"))
        .filter_map(|arguments| literal(arguments.first()?))
        .collect();
    let unused: Vec<&str> = PART_KEYS.into_iter().filter(|key| !called.contains(key)).collect();

    assert_eq!(unused, Vec::<&str>::new(), "no `t()` call for these keys");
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
        <span className="sr-only">{t('ui.close')}</span>
        <DialogClose data-slot="dialog-close" />
        export { Sidebar, SidebarTrigger, PaginationNext };
    "#;
    assert_eq!(fixed_part_texts("right.tsx", right), Vec::<String>::new());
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
    assert_eq!(fixed_attributes("fixed.tsx", fixed).len(), 3);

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

/// Each text of a part that a source has as a whole string literal or as a whole JSX text.
fn fixed_part_texts(file: &str, source: &str) -> Vec<String> {
    PART_ENGLISH
        .into_iter()
        .filter(|text| {
            source.match_indices(text).any(|(at, _)| {
                let (before, after) = (&source[..at], &source[at + text.len()..]);
                let literal = ['"', '\'', '`']
                    .into_iter()
                    .any(|quote| before.ends_with(quote) && after.starts_with(quote));
                // JSX text stands between a tag or an expression and the next one.
                let jsx_text = before.trim_end().ends_with(['>', '}']) && after.trim_start().starts_with(['<', '{']);

                literal || jsx_text
            })
        })
        .map(|text| format!("{file}: translate `{text}`"))
        .collect()
}

/// The texts that the forms in a file need: a name for each field, and a message for each rule and
/// for the type of each field.
fn form_keys(source: &str) -> Vec<String> {
    let mut keys = Vec::new();

    for marker in ["#[laravel::input]", "#[laravel::query]"] {
        for (at, _) in source.match_indices(marker) {
            let Some((_, body)) = source[at..].split_once('{') else {
                continue;
            };
            let body = body.split_once("\n}").map_or(body, |(body, _)| body);
            // The lines since the last field. A long attribute spans more than one.
            let mut attributes = String::new();

            for line in body.lines().map(str::trim) {
                let field = line.strip_prefix("pub ").and_then(|field| field.split_once(':'));
                let Some((name, kind)) = field else {
                    attributes.push_str(line);
                    continue;
                };

                keys.push(format!("validation.attributes.{name}"));
                for arguments in calls(&attributes, "validate") {
                    keys.extend(arguments.iter().flat_map(|rule| rule_keys(rule)));
                }
                keys.push(type_key(kind.trim().trim_end_matches(',')));
                attributes.clear();
            }
        }
    }

    keys
}

fn rule_keys(rule: &str) -> Vec<String> {
    let name = rule.split('(').next().unwrap_or(rule);
    // `password` stands for the rules that `PasswordRule` sets in `src/app.rs`.
    let names: &[&str] = match name {
        "password" => &[
            "min_length",
            "max_length",
            "max_bytes",
            "password_letters",
            "password_mixed_case",
            "password_numbers",
        ],
        _ => &[name],
    };

    names.iter().map(|name| format!("validation.{name}")).collect()
}

fn type_key(kind: &str) -> String {
    let kind = kind
        .strip_prefix("Option<")
        .and_then(|inner| inner.strip_suffix('>'))
        .unwrap_or(kind);
    let name = match kind {
        "String" | "Password" => "string",
        "bool" => "boolean",
        "u8" | "u16" | "u32" | "u64" | "i8" | "i16" | "i32" | "i64" => "integer",
        "f32" | "f64" => "numeric",
        _ => panic!("add the message for the type `{kind}` to `type_key`"),
    };

    format!("validation.{name}")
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
