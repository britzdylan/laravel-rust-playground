use laravel::auth::Auth;
use laravel::http::{Next, RequestId, middleware};
use laravel::prelude::*;

use crate::models::User;

/// Every log line of the request, and of the jobs that it queues, names the request and the user.
#[middleware]
pub async fn add_log_context(
    auth: Auth<User>,
    id: RequestId,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    laravel::context::add("request_id", id.to_string());

    if let Some(user_id) = auth.id().await? {
        laravel::context::add("user_id", user_id);
    }

    Ok(next.run(request).await)
}
