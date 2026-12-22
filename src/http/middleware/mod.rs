mod handle_inertia_requests;
mod user_locale;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::{HandleInertiaRequests, PAGE_TEXT_GROUPS};
pub use user_locale::set_user_locale;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
