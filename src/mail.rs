use laravel::mail::Mailable;
use laravel_rust_localization::{trans, trans_choice, trans_with};

/// The framework's verification and reset links work this long. It does not expose the value.
const LINK_MINUTES: u64 = 60;

/// Make it, and queue it, inside `in_locale_of`, so the text is in the recipient's language.
#[derive(Mailable)]
#[mail(subject = "{subject}")]
pub struct Welcome {
    pub subject: String,
    pub heading: String,
    pub body: String,
    pub action: String,
    pub rights: String,
    pub dashboard_url: String,
}

impl Welcome {
    pub fn new(first_name: &str, dashboard_url: String) -> Self {
        Self {
            subject: trans("mail.welcome.subject"),
            heading: trans_with("mail.welcome.heading", [("name", first_name)]),
            body: trans("mail.welcome.body"),
            action: trans("mail.welcome.action"),
            rights: trans("mail.footer.rights"),
            dashboard_url,
        }
    }
}

#[derive(Mailable)]
#[mail(subject = "{subject}", view = "mail.link")]
pub struct VerifyYourEmail {
    pub subject: String,
    pub body: String,
    pub action: String,
    pub expires: String,
    pub link_fallback: String,
    pub rights: String,
    pub url: String,
}

impl VerifyYourEmail {
    pub fn new(url: String) -> Self {
        let app = laravel::config().app.name.clone();

        Self {
            subject: trans("mail.verify.subject"),
            body: trans_with("mail.verify.body", [("app", app.as_str())]),
            action: trans("mail.verify.action"),
            expires: trans_choice("mail.verify.expires", LINK_MINUTES, ()),
            link_fallback: trans("mail.link_fallback"),
            rights: trans("mail.footer.rights"),
            url,
        }
    }
}

#[derive(Mailable)]
#[mail(subject = "{subject}", view = "mail.link")]
pub struct ResetYourPassword {
    pub subject: String,
    pub body: String,
    pub action: String,
    pub expires: String,
    pub link_fallback: String,
    pub rights: String,
    pub url: String,
    pub token: String,
}

impl ResetYourPassword {
    pub fn new(url: String, token: String) -> Self {
        let app = laravel::config().app.name.clone();

        Self {
            subject: trans("mail.reset.subject"),
            body: trans_with("mail.reset.body", [("app", app.as_str())]),
            action: trans("mail.reset.action"),
            expires: trans_choice("mail.reset.expires", LINK_MINUTES, ()),
            link_fallback: trans("mail.link_fallback"),
            rights: trans("mail.footer.rights"),
            url,
            token,
        }
    }
}

#[derive(Mailable)]
#[mail(subject = "{subject}")]
pub struct PasswordChanged {
    pub subject: String,
    pub body: String,
    pub warning: String,
    pub rights: String,
}

impl PasswordChanged {
    pub fn new(first_name: &str) -> Self {
        let app = laravel::config().app.name.clone();

        Self {
            subject: trans("mail.password_changed.subject"),
            body: trans_with(
                "mail.password_changed.body",
                [("name", first_name), ("app", app.as_str())],
            ),
            warning: trans("mail.password_changed.warning"),
            rights: trans("mail.footer.rights"),
        }
    }
}
