use laravel::auth::{Authenticate, RequireVerifiedEmail};
use laravel::http::middleware::{Throttle, ValidateSignature};
use laravel::prelude::*;
use serde_json::json;

use crate::http::guards::{JwtGuard, ensure_active_account};
use crate::http::handlers::{auth, catalogs, information_requests, tokens, users};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route
        .post("/register", auth::register)
        .middleware(Throttle::per_minute(5).bucket("register"));
    route
        .post("/login", auth::login)
        .middleware(Throttle::per_minute(30).bucket("login"));
    route
        .post("/forgot-password", auth::forgot_password)
        .middleware(Throttle::per_minute(5).bucket("forgot-password"));
    route
        .post("/reset-password", auth::reset_password)
        .middleware(Throttle::per_minute(5).bucket("reset-password"));
    route
        .get("/email/verify/{id}/{hash}", auth::verify_email)
        .middleware(ValidateSignature)
        .middleware(Throttle::per_minute(6).bucket("email-verification"));

    route.get("/users/{user}", users::show);

    route.get("/zones", catalogs::zones_index);
    route.get("/categories", catalogs::categories_index);
    route.get("/tags", catalogs::tags_index);
    route.get("/organizations", catalogs::organizations_index);
    route.get("/licenses", catalogs::licenses_index);

    route
        .middleware(Authenticate::via::<JwtGuard>())
        .middleware(ensure_active_account)
        .group(|route| {
            route.get("/me", users::me);
            route.patch("/me", users::update_me);
            route
                .patch("/me/password", users::update_password)
                .middleware(Throttle::per_minute(6).bucket("password-update"));
            route
                .patch("/me/email", users::update_email)
                .middleware(Throttle::per_minute(6).bucket("email-update"));
            route
                .post("/me/anonymize", users::anonymize_me)
                .middleware(Throttle::per_minute(3).bucket("account-anonymize"));
            route.post("/logout", auth::logout);
            route.post("/logout-all", auth::logout_all);
            route
                .post("/email/verification-notification", auth::resend_verification)
                .middleware(Throttle::per_minute(6).bucket("verification-resend"));
            route.get("/tokens", tokens::index);
            route.delete("/tokens/{api_token}", tokens::destroy);

            route.middleware(RequireVerifiedEmail).group(|route| {
                route.get("/information-requests", information_requests::index);
                route.post("/information-requests", information_requests::store);
                route.get(
                    "/information-requests/{information_request}",
                    information_requests::show,
                );
                route.patch(
                    "/information-requests/{information_request}",
                    information_requests::update,
                );
                route.delete(
                    "/information-requests/{information_request}",
                    information_requests::destroy,
                );
                route.post(
                    "/information-requests/{information_request}/events",
                    information_requests::store_event,
                );

                route.patch("/users/{user}/role", users::update_role);
                route.post("/users/{user}/anonymize", users::anonymize);

                route.post("/zones", catalogs::zones_store);
                route.patch("/zones/{zone}", catalogs::zones_update);
                route.delete("/zones/{zone}", catalogs::zones_destroy);
                route.post("/categories", catalogs::categories_store);
                route.patch("/categories/{category}", catalogs::categories_update);
                route.delete("/categories/{category}", catalogs::categories_destroy);
                route.post("/tags", catalogs::tags_store);
                route.patch("/tags/{tag}", catalogs::tags_update);
                route.delete("/tags/{tag}", catalogs::tags_destroy);
                route.post("/organizations", catalogs::organizations_store);
                route.patch("/organizations/{organization}", catalogs::organizations_update);
                route.delete("/organizations/{organization}", catalogs::organizations_destroy);
                route.post("/licenses", catalogs::licenses_store);
                route.patch("/licenses/{license}", catalogs::licenses_update);
                route.delete("/licenses/{license}", catalogs::licenses_destroy);
            });
        });
}
