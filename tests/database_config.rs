use laravel::config::database::{Database, Source};

#[test]
fn server_configuration_remains_env_driven_postgres() {
    let app = app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("DB_CONNECTION", "postgres"),
            ("DATABASE_URL", "postgres://postgres:password@127.0.0.1:5432/laravel"),
        ])
        .create();

    let database = app.config().section::<Database>();
    assert_eq!(database.default, "postgres");

    let connection = database
        .connections
        .get("postgres")
        .expect("postgres connection should exist");
    match &connection.source {
        Source::Url(url) => assert_eq!(url, "postgres://postgres:password@127.0.0.1:5432/laravel"),
        other => panic!("expected the server URL configuration, got {other:?}"),
    }
}
