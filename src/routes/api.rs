use laravel::auth::Authenticate;
use laravel::http::middleware::{Throttle, ValidateSignature};
use laravel::prelude::*;
use serde_json::json;

use crate::http::guards::JwtGuard;
use crate::http::handlers::{auth, users};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route
        .post("/register", auth::register)
        .middleware(Throttle::per_minute(5).bucket("register"));
    route
        .post("/login", auth::login)
        .middleware(Throttle::per_minute(30).bucket("login"));
    route
        .get("/email/verify/{id}/{hash}", auth::verify_email)
        .middleware(ValidateSignature)
        .middleware(Throttle::per_minute(6).bucket("email-verification"));

    route.middleware(Authenticate::via::<JwtGuard>()).group(|route| {
        route.get("/me", users::me);
        route.post("/logout", auth::logout);
        route
            .post("/email/verification-notification", auth::resend_verification)
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));
    });
}
