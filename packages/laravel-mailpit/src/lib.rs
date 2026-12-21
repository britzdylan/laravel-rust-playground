//! Delivers an application's email to a local [Mailpit](https://mailpit.axllent.org) inbox.
//!
//! Register [`MailpitServiceProvider`] in `src/app.rs`, then set `MAIL_MAILER=mailpit`.
//! `MAILPIT_URL` points at Mailpit's web server and defaults to `http://127.0.0.1:8025`.

mod transport;

use laravel::config::mail::MailerConfig;
use laravel::config::{Config, Env, Section};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

pub use transport::MailpitTransport;

#[derive(Debug, Clone, Section)]
pub struct MailpitConfig {
    #[env("MAILPIT_URL", default = "http://127.0.0.1:8025")]
    pub url: String,
}

pub struct MailpitServiceProvider;

impl ServiceProvider for MailpitServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);

        config.mail.add_mailer("mailpit", MailerConfig::custom("mailpit"));
    }

    fn register(&self, app: &mut Registrar) {
        app.mail().extend("mailpit", async |app, _mailer| {
            let url = app.config().section::<MailpitConfig>().url.clone();

            Ok(MailpitTransport { url })
        });
    }
}
