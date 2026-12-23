use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel_rust_localization::trans;

/// The theme lives in the browser, so the page has no data.
pub async fn show() -> Page {
    head::merge(Head::new().title(trans("settings.appearance.title")));

    inertia::render("settings/Appearance", props! {})
}
