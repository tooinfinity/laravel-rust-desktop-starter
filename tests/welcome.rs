use laravel::testing::prelude::*;

#[laravel::test]
async fn the_welcome_page_renders(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Welcome")
        .equals("desktop", cfg!(feature = "desktop"));
}

#[cfg(not(feature = "desktop"))]
#[laravel::test]
async fn dialog_demo_routes_are_unavailable_in_server_mode(app: Application) {
    app.get("/dialogs").await.assert_not_found();
    app.post("/dialogs/open").await.assert_not_found();
    app.post("/dialogs/save").await.assert_not_found();
}
