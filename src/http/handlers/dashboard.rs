use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel_rust_localization::trans;

#[laravel::auth::page(home)]
pub async fn show() -> Page {
    head::merge(Head::new().title(trans("dashboard.title")));

    inertia::render("Dashboard", props! {})
}
