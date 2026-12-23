//! The `smtp` mailer. The framework has no SMTP transport of its own.

use std::net::IpAddr;
use std::time::Duration;

use laravel::config::Section;
use laravel::config::mail::MailerConfig;
use laravel::foundation::ApplicationBuilder;
use laravel::mail::{Address, Email, SentMessage, Transport};
use lettre::address::Envelope;
use lettre::transport::smtp::authentication::Credentials;
use lettre::transport::smtp::client::{Tls, TlsParameters};
use lettre::transport::smtp::extension::ClientId;
use lettre::{AsyncSmtpTransport, AsyncTransport, Tokio1Executor};

const DRIVER: &str = "smtp";
/// The port where TLS starts with the first byte.
const SMTPS_PORT: u16 = 465;
/// The longest that one email can take, from the connection to the last answer.
const TIMEOUT: Duration = Duration::from_secs(60);

#[derive(Clone, Section)]
pub struct Smtp {
    #[env("MAIL_HOST", default = "127.0.0.1")]
    pub host: String,
    #[env("MAIL_PORT", default = 587)]
    pub port: u16,
    #[env("MAIL_USERNAME")]
    pub username: Option<String>,
    #[env("MAIL_PASSWORD")]
    pub password: Option<String>,
}

pub fn register(app: ApplicationBuilder) -> ApplicationBuilder {
    app.with_config(|config, _| {
        config.mail.add_mailer(DRIVER, MailerConfig::custom(DRIVER));
    })
    .with_services(|app| {
        app.mail().extend(DRIVER, async |app, _| {
            let config = app.config();

            SmtpTransport::new(config.section::<Smtp>(), &config.app.url)
        });
    })
}

struct SmtpTransport {
    client: AsyncSmtpTransport<Tokio1Executor>,
    server: String,
}

impl SmtpTransport {
    fn new(smtp: &Smtp, app_url: &str) -> laravel::Result<Self> {
        let mut client = AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&smtp.host)
            .port(smtp.port)
            .tls(tls(smtp)?);

        if let Some(username) = smtp.username.clone().filter(|username| !username.is_empty()) {
            client = client.credentials(Credentials::new(username, smtp.password.clone().unwrap_or_default()));
        }

        // Without it, the server gets the name of the machine, which is a random ID in a container.
        if let Some(domain) = public_domain(app_url) {
            client = client.hello_name(ClientId::Domain(domain));
        }

        Ok(Self {
            client: client.build(),
            server: format!("{}:{}", smtp.host, smtp.port),
        })
    }
}

impl Transport for SmtpTransport {
    async fn send(&self, email: &Email) -> laravel::Result<SentMessage> {
        let recipients = email.to().iter().chain(email.cc()).chain(email.bcc());
        let envelope = Envelope::new(
            Some(address(email.from())?),
            recipients.map(address).collect::<laravel::Result<_>>()?,
        )?;
        let message = email.to_mime().await?;
        let server = &self.server;

        match tokio::time::timeout(TIMEOUT, self.client.send_raw(&envelope, &message)).await {
            Ok(Ok(_)) => Ok(SentMessage::default()),
            Ok(Err(error)) if error.status().is_some() => Err(laravel::Error::msg(format!(
                "the SMTP server {server} refused the email: {error}"
            ))),
            Ok(Err(error)) => Err(laravel::Error::msg(format!(
                "the SMTP server {server} couldn't be reached: {error}"
            ))),
            Err(_) => Err(laravel::Error::msg(format!(
                "the SMTP server {server} didn't answer in time"
            ))),
        }
    }
}

/// Only a server on this machine, such as Mailpit, can get an email without encryption.
fn tls(smtp: &Smtp) -> laravel::Result<Tls> {
    let local = smtp.host == "localhost" || smtp.host.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback());

    if local && smtp.port != SMTPS_PORT {
        return Ok(Tls::None);
    }

    let parameters = TlsParameters::new(smtp.host.clone())?;

    Ok(if smtp.port == SMTPS_PORT {
        Tls::Wrapper(parameters)
    } else {
        Tls::Required(parameters)
    })
}

/// The address as a server takes it, with a domain such as `bücher.de` in its ASCII form.
fn address(address: &Address) -> laravel::Result<lettre::Address> {
    let (user, domain) = address.email().rsplit_once('@').unwrap_or((address.email(), ""));

    Ok(lettre::Address::new(user, idna::domain_to_ascii(domain)?)?)
}

fn public_domain(url: &str) -> Option<String> {
    let host = url.split_once("://")?.1.split(['/', ':', '?', '#']).next()?;

    (host.contains('.') && host.parse::<IpAddr>().is_err()).then(|| host.to_owned())
}
