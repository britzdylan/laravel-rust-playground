use laravel::http::middleware::TokenMismatch;
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use laravel_rust_localization::{LocalizationConfig, Scope, ValidationTranslator};
use serde::Serialize;
use serde_json::{Value, json};

use crate::http::codes::{self, Code};

/// A successful API response: `{ "success": true, "message": "M_…", "data": … }`.
///
/// `message` is a code the client translates, never a sentence.
pub struct Envelope<T> {
    status: StatusCode,
    message: Code,
    data: T,
    meta: Option<Meta>,
}

/// Where a page of a list is in the whole list.
#[derive(Serialize)]
struct Meta {
    page: u64,
    per_page: u64,
    total: u64,
    last_page: u64,
}

impl<T: Serialize> Envelope<T> {
    pub fn ok(message: Code, data: T) -> Self {
        Self {
            status: StatusCode::OK,
            message,
            data,
            meta: None,
        }
    }

    pub fn created(message: Code, data: T) -> Self {
        Self {
            status: StatusCode::CREATED,
            ..Self::ok(message, data)
        }
    }
}

impl Envelope<()> {
    pub fn message(message: Code) -> Self {
        Self::ok(message, ())
    }
}

impl<T: Serialize> Envelope<Vec<T>> {
    /// One page of a list: the items in `data`, and their place in the list in `meta`.
    pub fn page(message: Code, page: Paginator<T>) -> Self {
        let meta = Meta {
            page: page.current_page(),
            per_page: page.per_page(),
            total: page.total(),
            last_page: page.last_page(),
        };

        Self {
            meta: Some(meta),
            ..Self::ok(message, page.into_items())
        }
    }
}

impl<T: Serialize> IntoResponse for Envelope<T> {
    fn into_response(self) -> Response {
        let mut body = json!({
            "success": true,
            "message": self.message,
            "data": self.data,
        });

        if let Some(meta) = self.meta {
            body["meta"] = json!(meta);
        }

        (self.status, Json(body)).into_response()
    }
}

/// An API failure carrying its own error code, such as `E_INVALID_CREDENTIALS`.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct Failure(pub Code);

pub fn fail(status: u16, code: Code) -> laravel::Error {
    laravel::Error::new(status, Failure(code))
}

/// Renders every error on an API route, and on `/ready`, as
/// `{ "success": false, "message": "E_…", "status": … }`, adding `errors` for invalid input.
/// Register it with `errors.respond` in `src/app.rs`.
pub fn render_error(response: Response, error: &laravel::Error, request: &Request) -> Response {
    if !answers_json(request.path()) {
        return response;
    }

    let status = response.status();

    let mut body = json!({
        "success": false,
        "message": error_code(error, status),
        "status": status.as_u16(),
    });

    if let Some(invalid) = error.downcast_ref::<InvalidInput>() {
        body["errors"] = translated(invalid);
    }

    response.with_body(Json(body))
}

/// The package translates the framework's own response, which the envelope replaces.
fn translated(errors: &InvalidInput) -> Value {
    let translated = Scope::current().and_then(|scope| {
        // The templates that the application registers, which the package's own response gets too.
        let templates = laravel::config()
            .section::<LocalizationConfig>()
            .validation_templates
            .clone();

        ValidationTranslator::with_templates(scope.translator().clone(), templates).translate(errors, scope.locale())
    });

    json!(translated.as_ref().unwrap_or(errors))
}

fn answers_json(path: &str) -> bool {
    path == "/ready" || path == "/api" || path.starts_with("/api/")
}

fn error_code(error: &laravel::Error, status: StatusCode) -> Code {
    if let Some(&Failure(code)) = error.downcast_ref::<Failure>() {
        return code;
    }

    if error.is::<InvalidInput>() {
        return codes::E_VALIDATION_ERROR;
    }

    if error.is::<TokenMismatch>() {
        return codes::E_TOKEN_MISMATCH;
    }

    match status.as_u16() {
        401 => codes::E_UNAUTHENTICATED,
        403 => codes::E_FORBIDDEN,
        404 => codes::E_NOT_FOUND,
        405 => codes::E_METHOD_NOT_ALLOWED,
        413 => codes::E_PAYLOAD_TOO_LARGE,
        429 => codes::E_TOO_MANY_REQUESTS,
        500.. => codes::E_SERVER_ERROR,
        _ => codes::E_BAD_REQUEST,
    }
}
