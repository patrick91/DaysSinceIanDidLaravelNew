use laravel::prelude::*;

use crate::http::handlers::counter;

pub fn routes(route: &mut Router) {
    route.get("/", counter::show);

    route.fallback(async || laravel::abort(404));
}
