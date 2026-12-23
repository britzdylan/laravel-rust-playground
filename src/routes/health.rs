use laravel::prelude::*;

use crate::http::handlers::readiness;

/// These routes have no middleware group, so a probe starts no session.
pub fn routes(route: &mut Router) {
    route.get("/ready", readiness::show);
}
