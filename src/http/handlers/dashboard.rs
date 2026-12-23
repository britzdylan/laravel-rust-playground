use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::lang;

#[laravel::auth::page(home)]
pub async fn show() -> Page {
    head::merge(Head::new().title(lang::get!("Dashboard")));

    inertia::render("Dashboard", props! {})
}
