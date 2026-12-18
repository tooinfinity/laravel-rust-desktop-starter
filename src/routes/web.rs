use laravel::prelude::*;
use laravel::routing::{Action, resource};

#[cfg(feature = "desktop")]
use crate::http::handlers::dialogs;
use crate::http::handlers::{notes, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    resource!(notes).except([Action::Create, Action::Show]);

    #[cfg(feature = "desktop")]
    {
        route.get("/dialogs", dialogs::index);
        route.post("/dialogs/open", dialogs::open);
        route.post("/dialogs/save", dialogs::save);
    }

    route.fallback(async || laravel::abort(404));
}
