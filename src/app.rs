use laravel::cookie::EncryptCookies;
use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::PreventRequestForgery;
use laravel::session::StartSession;
use laravel::validation::PasswordRule;
use laravel::{Application, inertia, model};

use crate::config::services::Proxies;
use crate::http::envelope;
use crate::http::middleware::{HandleInertiaRequests, add_log_context, localize};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_providers(|providers| {
            providers.add(smtp_for_laravel::SmtpServiceProvider);
        })
        .with_services(|app| {
            app.instance(PasswordRule::min(8).max(255).letters().mixed_case().numbers());
        })
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .routes(routes::health::routes)
                .health("/up");
        })
        .with_middleware(|middleware, config| {
            let proxies = &config.section::<Proxies>().trusted;

            if !proxies.is_empty() {
                middleware.trust_proxies(proxies);
            }

            middleware.web(|web| {
                web.append(add_log_context)
                    .append(localize)
                    .append(inertia::middleware(HandleInertiaRequests));
            });

            // The API shares the web session cookie, since apps are served from one domain...
            middleware.api(|api| {
                api.append(EncryptCookies::default())
                    .append(StartSession)
                    .append(PreventRequestForgery::default())
                    .append(add_log_context)
                    .append(localize);
            });
        })
        // The app is open to the internet, so a client must not choose the IDs of its traces.
        .with_logging(|logging, _| {
            logging.continue_incoming_traces(false);
        })
        .with_errors(|errors, _| {
            errors.respond(envelope::render_error);
        })
}

pub fn create() -> Application {
    configure().create()
}
