use laravel::mail::Mailable;
use laravel_rust_localization::{trans, trans_with};

/// Make it inside `in_locale_of`, so the text is in the recipient's language before the email goes
/// on the queue.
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
#[mail(subject = "Your password was changed")]
pub struct PasswordChanged {
    pub first_name: String,
}
