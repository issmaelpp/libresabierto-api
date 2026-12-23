use laravel::auth::{Authenticate, RequireVerifiedEmail};
use laravel::http::middleware::{Throttle, ValidateSignature};
use laravel::prelude::*;
use serde_json::json;

use crate::http::guards::{JwtGuard, ensure_active_account};
use crate::http::handlers::{
    analyses, analysis_claims, analysis_comments, analysis_dataset_versions, analysis_publications, analysis_surveys,
    article_comments, article_publications, article_reactions, article_sources, articles, auth, catalogs,
    claim_reviews, claim_sources, dataset_publications, dataset_versions, datasets, information_request_documents,
    information_request_publications, information_requests, moderation_actions, openapi, reports, sources,
    survey_questions, survey_results, survey_statuses, survey_submissions, surveys, tokens, users,
};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.get("/openapi.yaml", openapi::yaml);
    route.get("/openapi.json", openapi::json);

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

    route.get(
        "/information-requests/public/{public_url}",
        information_requests::show_public,
    );
    route.get(
        "/public/information-requests/{public_url}",
        information_requests::show_public,
    );

    route.get("/zones", catalogs::zones_index);
    route.get("/categories", catalogs::categories_index);
    route.get("/tags", catalogs::tags_index);
    route.get("/organizations", catalogs::organizations_index);
    route.get("/licenses", catalogs::licenses_index);

    route.get("/articles", articles::index);
    route.get("/articles/{article}", articles::show);
    route.get("/articles/{article}/comments", article_comments::index);

    route.get("/datasets", datasets::index);
    route.get("/datasets/{dataset}", datasets::show);
    route.get("/datasets/{dataset}/versions", dataset_versions::index);
    route.get("/datasets/{dataset}/versions/{dataset_version}", dataset_versions::show);
    route.get(
        "/datasets/{dataset}/versions/{dataset_version}/manifest",
        dataset_versions::manifest,
    );
    route.get(
        "/datasets/{dataset}/versions/{dataset_version}/resources/{dataset_resource}/download",
        dataset_versions::download_resource,
    );
    route.get(
        "/datasets/{dataset}/versions/{dataset_version}/resources/{dataset_resource}/verification",
        dataset_versions::verify_resource,
    );

    route.get("/surveys", surveys::index);
    route.get("/surveys/{survey}", surveys::show);
    route.get("/surveys/{survey}/results", survey_results::show);

    route.get("/analyses", analyses::index);
    route.get("/analyses/{analysis}", analyses::show);
    route.get("/analyses/{analysis}/comments", analysis_comments::index);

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
            route.get("/me/reports", reports::my_reports);
            route.post("/logout", auth::logout);
            route.post("/logout-all", auth::logout_all);
            route
                .post("/email/verification-notification", auth::resend_verification)
                .middleware(Throttle::per_minute(6).bucket("verification-resend"));
            route.get("/tokens", tokens::index);
            route.delete("/tokens/{api_token}", tokens::destroy);
            route.get("/reports", reports::index);
            route.get("/reports/{report}", reports::show);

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
                route.get(
                    "/information-requests/{information_request}/documents",
                    information_request_documents::index,
                );
                route.post(
                    "/information-requests/{information_request}/documents",
                    information_request_documents::store,
                );
                route.get(
                    "/information-requests/{information_request}/documents/{information_request_document}",
                    information_request_documents::show,
                );
                route.post(
                    "/information-requests/{information_request}/publication",
                    information_request_publications::store,
                );
                route.delete(
                    "/information-requests/{information_request}/publication",
                    information_request_publications::destroy,
                );

                route.post("/sources", sources::store);
                route.post("/articles", articles::store);
                route.post("/articles/{article}/sources", article_sources::store);
                route.delete("/articles/{article}/sources/{article_source}", article_sources::destroy);
                route.patch("/articles/{article}", articles::update);
                route.delete("/articles/{article}", articles::destroy);
                route.post(
                    "/articles/{article}/review-submissions",
                    article_publications::submit_review,
                );
                route.post("/articles/{article}/publication", article_publications::store);
                route.delete("/articles/{article}/publication", article_publications::destroy);
                route.post("/articles/{article}/comments", article_comments::store);
                route.patch(
                    "/articles/{article}/comments/{article_comment}",
                    article_comments::update,
                );
                route.delete(
                    "/articles/{article}/comments/{article_comment}",
                    article_comments::destroy,
                );
                route.post("/articles/{article}/reactions", article_reactions::store);
                route.delete("/articles/{article}/reactions/{kind}", article_reactions::destroy);

                route.post("/datasets", datasets::store);
                route.patch("/datasets/{dataset}", datasets::update);
                route.delete("/datasets/{dataset}", datasets::destroy);
                route.post("/datasets/{dataset}/publication", dataset_publications::store);
                route.delete("/datasets/{dataset}/publication", dataset_publications::destroy);
                route.post("/datasets/{dataset}/versions", dataset_versions::store);
                route.post(
                    "/datasets/{dataset}/versions/{dataset_version}/publication",
                    dataset_versions::publish,
                );
                route.post(
                    "/datasets/{dataset}/versions/{dataset_version}/resources",
                    dataset_versions::store_resource,
                );

                route.post("/surveys", surveys::store);
                route.patch("/surveys/{survey}", surveys::update);
                route.delete("/surveys/{survey}", surveys::destroy);
                route.post("/surveys/{survey}/open", survey_statuses::open);
                route.post("/surveys/{survey}/close", survey_statuses::close);
                route.post("/surveys/{survey}/archive", survey_statuses::archive);
                route.post("/surveys/{survey}/questions", survey_questions::store);
                route.patch(
                    "/surveys/{survey}/questions/{survey_question}",
                    survey_questions::update,
                );
                route.delete(
                    "/surveys/{survey}/questions/{survey_question}",
                    survey_questions::destroy,
                );
                route.post("/surveys/{survey}/submissions", survey_submissions::store);

                route.post("/analyses", analyses::store);
                route.patch("/analyses/{analysis}", analyses::update);
                route.delete("/analyses/{analysis}", analyses::destroy);
                route.post("/analyses/{analysis}/open", analysis_publications::open);
                route.post("/analyses/{analysis}/publication", analysis_publications::store);
                route.delete("/analyses/{analysis}/publication", analysis_publications::destroy);
                route.post(
                    "/analyses/{analysis}/dataset-versions",
                    analysis_dataset_versions::store,
                );
                route.delete(
                    "/analyses/{analysis}/dataset-versions/{analysis_dataset_version}",
                    analysis_dataset_versions::destroy,
                );
                route.post("/analyses/{analysis}/surveys", analysis_surveys::store);
                route.delete(
                    "/analyses/{analysis}/surveys/{analysis_survey}",
                    analysis_surveys::destroy,
                );
                route.post("/analyses/{analysis}/claims", analysis_claims::store);
                route.patch("/analyses/{analysis}/claims/{analysis_claim}", analysis_claims::update);
                route.post(
                    "/analyses/{analysis}/claims/{analysis_claim}/sources",
                    claim_sources::store,
                );
                route.delete(
                    "/analyses/{analysis}/claims/{analysis_claim}/sources/{claim_source}",
                    claim_sources::destroy,
                );
                route.post(
                    "/analyses/{analysis}/claims/{analysis_claim}/reviews",
                    claim_reviews::store,
                );
                route.post("/analyses/{analysis}/comments", analysis_comments::store);
                route.patch(
                    "/analyses/{analysis}/comments/{analysis_comment}",
                    analysis_comments::update,
                );
                route.delete(
                    "/analyses/{analysis}/comments/{analysis_comment}",
                    analysis_comments::destroy,
                );

                route.post("/reports", reports::store);
                route.get("/moderation/actions", moderation_actions::index);
                route.post("/moderation/actions", moderation_actions::store);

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
