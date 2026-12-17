use laravel::prelude::*;
use laravel::routing::{Action, resource};

use crate::http::handlers::{notes, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    resource!(notes).except([Action::Create, Action::Show]);

    route.fallback(async || laravel::abort(404));
}
