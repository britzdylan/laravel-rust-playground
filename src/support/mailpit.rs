use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use laravel::http::client;
use laravel::mail::{Address, Email, SentMessage, Transport};
use serde::Deserialize;
use serde_json::{Value, json};

/// Delivers email to a local Mailpit inbox through its send API, for development.
pub struct MailpitTransport {
    pub url: String,
}

#[derive(Deserialize)]
struct Accepted {
    #[serde(rename = "ID")]
    id: String,
}

impl Transport for MailpitTransport {
    async fn send(&self, email: &Email) -> laravel::Result<SentMessage> {
        let mut attachments = Vec::with_capacity(email.attachments().len());

        for attachment in email.attachments() {
            attachments.push(json!({
                "Filename": attachment.file_name(),
                "ContentType": attachment.mime_type(),
                "ContentID": attachment.content_id(),
                "Content": STANDARD.encode(attachment.bytes().await?),
            }));
        }

        let accepted: Accepted = client::post(format!("{}/api/v1/send", self.url.trim_end_matches('/')))
            .json(json!({
                "From": address(email.from()),
                "To": email.to().iter().map(address).collect::<Vec<_>>(),
                "Cc": email.cc().iter().map(address).collect::<Vec<_>>(),
                "Bcc": email.bcc().iter().map(Address::email).collect::<Vec<_>>(),
                "ReplyTo": email.reply_to().iter().map(address).collect::<Vec<_>>(),
                "Subject": email.subject(),
                "HTML": email.html(),
                "Text": email.text(),
                "Headers": email.headers().iter().map(|(name, value)| (name.clone(), Value::from(value.as_str()))).collect::<serde_json::Map<_, _>>(),
                "Tags": email.tags().iter().map(|(name, _)| name).collect::<Vec<_>>(),
                "Attachments": attachments,
            }))
            .ensure_successful()
            .await?
            .json()?;

        Ok(SentMessage::new(accepted.id))
    }
}

fn address(address: &Address) -> Value {
    json!({ "Email": address.email(), "Name": address.name() })
}
