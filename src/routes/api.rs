use laravel::auth::Authenticate;
use laravel::prelude::*;
use serde_json::json;

use crate::http::guards::JwtGuard;
use crate::http::handlers::users;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.get("/me", users::me).middleware(Authenticate::via::<JwtGuard>());
}
