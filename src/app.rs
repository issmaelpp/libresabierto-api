use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel::model;

use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_routing(|routing, _| {
            routing.api(routes::api::routes).api_prefix("/api/v1").health("/up");
        })
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
}

pub fn create() -> Application {
    configure().create()
}
