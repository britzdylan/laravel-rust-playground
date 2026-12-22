use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Localization {
    /// The language for visitors whose browser asks for none that `resources/lang` has.
    #[env("APP_LOCALE", default = "en")]
    pub locale: String,
}
