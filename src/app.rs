use laravel::cookie::EncryptCookies;
use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::PreventRequestForgery;
use laravel::session::StartSession;
use laravel::validation::PasswordRule;
use laravel::{Application, inertia, model};
use laravel_rust_localization::{LocalizationConfig, LocalizationExt, Source};

use crate::config::services::Proxies;
use crate::http::envelope;
use crate::http::middleware::{HandleInertiaRequests, add_log_context, set_user_locale};
use crate::models::User;
use crate::{lang, routes};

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
        .with_localization_config(|localization| {
            localization.lang_path = "resources/lang".into();
            // No `?lang=` or cookie: the user's setting, then the browser's language.
            localization.sources = vec![Source::AcceptLanguage];

            for (rule, english) in lang::FRAMEWORK_ERRORS {
                localization.add_validation_template(rule, english);
            }
        })
        // The package starts without language files, and pages then show the keys.
        .booted(async |app| {
            let config = app.config();
            let lang = &config.section::<LocalizationConfig>().lang_path;
            let english = config.app.base_path.join(lang).join("en.json");

            if !english.is_file() {
                return Err(laravel::Error::msg(format!("{} is missing", english.display())));
            }

            Ok(())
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
                    .append(set_user_locale)
                    .append(inertia::middleware(HandleInertiaRequests));
            });

            // The API shares the web session cookie, since apps are served from one domain...
            middleware.api(|api| {
                api.append(EncryptCookies::default())
                    .append(StartSession)
                    .append(PreventRequestForgery::default())
                    .append(add_log_context)
                    .append(set_user_locale);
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
