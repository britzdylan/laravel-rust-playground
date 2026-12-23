use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::lang;

/// The theme lives in the browser, so the page has no data.
pub async fn show() -> Page {
    head::merge(Head::new().title(lang::get!("Appearance")));

    inertia::render("settings/Appearance", props! {})
}
