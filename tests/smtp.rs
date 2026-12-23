use laravel::mail::{self, Message};
use laravel::testing::prelude::*;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

/// An SMTP server without encryption, which takes one connection and gives the lines that it got.
async fn server() -> (u16, JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();

    let received = tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        let mut stream = BufReader::new(stream);
        let (mut lines, mut in_message) = (Vec::new(), false);
        stream.write_all(b"220 ready\r\n").await.unwrap();

        loop {
            let mut line = String::new();
            if stream.read_line(&mut line).await.unwrap_or(0) == 0 {
                return lines;
            }

            let line = line.trim_end().to_owned();
            let answer: &[u8] = match line.as_str() {
                "." => b"250 taken\r\n",
                _ if in_message => b"",
                "DATA" => b"354 go on\r\n",
                "QUIT" => b"221 bye\r\n",
                _ if line.starts_with("EHLO") => b"250-server\r\n250 AUTH PLAIN\r\n",
                _ if line.starts_with("AUTH") => b"235 hello\r\n",
                _ => b"250 ok\r\n",
            };
            in_message = (in_message || line == "DATA") && line != ".";
            lines.push(line);

            if stream.write_all(answer).await.is_err() {
                return lines;
            }
        }
    });

    (port, received)
}

fn app(host: &str, port: u16) -> Application {
    app::testing::configure()
        .with_envs([
            ("MAIL_MAILER", "smtp"),
            ("MAIL_HOST", host),
            ("MAIL_PORT", &port.to_string()),
            ("MAIL_USERNAME", "ada"),
            ("MAIL_PASSWORD", "secret"),
        ])
        .create()
}

async fn send() -> laravel::Result<()> {
    mail::to("ada@example.com")
        .bcc("hidden@bücher.example")
        .send(Message::new().subject("Hello").text("An email."))
        .await?;

    Ok(())
}

#[tokio::test]
async fn an_email_goes_to_each_recipient_and_hides_the_bcc() {
    let (port, received) = server().await;
    let app = app("127.0.0.1", port);

    app.scope(send).await.unwrap();
    let lines = received.await.unwrap();

    let recipients: Vec<&String> = lines.iter().filter(|line| line.starts_with("RCPT")).collect();
    assert_eq!(
        recipients,
        ["RCPT TO:<ada@example.com>", "RCPT TO:<hidden@xn--bcher-kva.example>"]
    );
    assert!(lines.iter().any(|line| line.starts_with("AUTH PLAIN")));
    assert!(lines.contains(&"Subject: Hello".to_owned()));
    assert!(!lines.iter().any(|line| line.to_lowercase().starts_with("bcc")));
}

/// `0.0.0.0` reaches this machine, but it is not a loopback address, so it counts as remote.
#[tokio::test]
async fn a_remote_server_without_encryption_gets_no_password_and_no_email() {
    let (port, received) = server().await;
    let app = app("0.0.0.0", port);

    assert!(app.scope(send).await.is_err());

    let lines = received.await.unwrap();
    assert!(
        !lines
            .iter()
            .any(|line| line.starts_with("AUTH") || line.starts_with("MAIL")),
        "{lines:?}"
    );
}
