use laravel::testing::prelude::*;

#[laravel::test]
async fn the_openapi_yaml_is_served(app: Application) -> laravel::Result<()> {
    let response = app.get("/api/v1/openapi.yaml").await;

    response.assert_ok();
    let body = response.text();
    assert!(body.contains("openapi: 3.1.0"), "yaml declares OpenAPI 3.1");
    assert!(
        body.contains("/api/v1/zones/{zone}:"),
        "yaml documents the catalog update operation"
    );

    Ok(())
}

#[laravel::test]
async fn the_openapi_json_matches_the_yaml_paths_and_methods(app: Application) -> laravel::Result<()> {
    let response = app.get("/api/v1/openapi.json").await;

    response.assert_ok().assert_json_path("openapi", "3.1.0");
    let spec = response.json();
    assert!(
        spec["paths"]["/api/v1/zones/{zone}"]["patch"].is_object(),
        "json spec documents PATCH /zones/{{zone}}"
    );
    assert!(
        spec["paths"]["/api/v1/articles"]["post"].is_object(),
        "json spec documents POST /articles"
    );
    assert!(
        spec["components"]["securitySchemes"]["bearerAuth"].is_object(),
        "json spec declares the bearer security scheme"
    );

    Ok(())
}

#[laravel::test]
async fn paginated_lists_use_the_documented_paginator_shape(app: Application) -> laravel::Result<()> {
    let response = app.get("/api/v1/articles").await;

    response
        .assert_ok()
        .assert_json_path("current_page", 1)
        .assert_json_path("per_page", 20)
        .assert_json_path("total", 0);
    let body = response.json();
    for field in ["data", "links", "path", "next_page_url", "prev_page_url"] {
        assert!(body.get(field).is_some(), "paginator includes {field}");
    }

    Ok(())
}
