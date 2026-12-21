use laravel::http::middleware::TokenMismatch;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::Serialize;
use serde_json::json;

/// A successful API response: `{ "success": true, "message": "M_…", "data": … }`.
///
/// `message` is a code the client translates, never a sentence.
pub struct Envelope<T> {
    status: StatusCode,
    message: &'static str,
    data: T,
}

impl<T: Serialize> Envelope<T> {
    pub fn ok(message: &'static str, data: T) -> Self {
        Self {
            status: StatusCode::OK,
            message,
            data,
        }
    }

    pub fn created(message: &'static str, data: T) -> Self {
        Self {
            status: StatusCode::CREATED,
            message,
            data,
        }
    }
}

impl Envelope<()> {
    pub fn message(message: &'static str) -> Self {
        Self::ok(message, ())
    }
}

impl<T: Serialize> IntoResponse for Envelope<T> {
    fn into_response(self) -> Response {
        let body = json!({
            "success": true,
            "message": self.message,
            "data": self.data,
        });

        (self.status, Json(body)).into_response()
    }
}

/// An API failure carrying its own error code, such as `E_INVALID_CREDENTIALS`.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct Failure(pub &'static str);

pub fn fail(status: u16, code: &'static str) -> laravel::Error {
    laravel::Error::new(status, Failure(code))
}

/// Renders every error on an API route as `{ "success": false, "message": "E_…", "status": … }`,
/// adding `errors` for invalid input. Register it with `errors.respond` in `src/app.rs`.
pub fn render_error(response: Response, error: &laravel::Error, request: &Request) -> Response {
    if !is_api(request.path()) {
        return response;
    }

    let status = response.status();

    let mut body = json!({
        "success": false,
        "message": error_code(error, status),
        "status": status.as_u16(),
    });

    if let Some(invalid) = error.downcast_ref::<InvalidInput>() {
        body["errors"] = json!(invalid);
    }

    response.with_body(Json(body))
}

fn is_api(path: &str) -> bool {
    path == "/api" || path.starts_with("/api/")
}

fn error_code(error: &laravel::Error, status: StatusCode) -> &'static str {
    if let Some(Failure(code)) = error.downcast_ref::<Failure>() {
        return code;
    }

    if error.is::<InvalidInput>() {
        return "E_VALIDATION_ERROR";
    }

    if error.is::<TokenMismatch>() {
        return "E_TOKEN_MISMATCH";
    }

    match status.as_u16() {
        401 => "E_UNAUTHENTICATED",
        403 => "E_FORBIDDEN",
        404 => "E_NOT_FOUND",
        405 => "E_METHOD_NOT_ALLOWED",
        413 => "E_PAYLOAD_TOO_LARGE",
        429 => "E_TOO_MANY_REQUESTS",
        500.. => "E_SERVER_ERROR",
        _ => "E_BAD_REQUEST",
    }
}
