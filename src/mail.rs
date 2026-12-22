use laravel::mail::Mailable;

use crate::lang::Translator;

/// The text is made in the recipient's language before the email goes on the queue.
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
    pub fn new(language: &Translator, first_name: &str, dashboard_url: String) -> Self {
        Self {
            subject: language.trans("mail.welcome.subject"),
            heading: language.trans_with("mail.welcome.heading", &[("name", &first_name)]),
            body: language.trans("mail.welcome.body"),
            action: language.trans("mail.welcome.action"),
            rights: language.trans("mail.footer.rights"),
            dashboard_url,
        }
    }
}

#[derive(Mailable)]
#[mail(subject = "Your password was changed")]
pub struct PasswordChanged {
    pub first_name: String,
}
