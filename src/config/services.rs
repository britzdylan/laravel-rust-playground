use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Mailpit {
    #[env("MAILPIT_URL", default = "http://127.0.0.1:8025")]
    pub url: String,
}
