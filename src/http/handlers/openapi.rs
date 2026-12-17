use laravel::prelude::*;
use serde_json::Value;

const OPENAPI_YAML: &str = include_str!("../../../docs/openapi.yaml");

pub async fn yaml() -> Response {
    OPENAPI_YAML
        .into_response()
        .with_header("content-type", "application/yaml; charset=utf-8")
}

pub async fn json() -> laravel::Result<Json<Value>> {
    let spec: Value = serde_yaml_ng::from_str(OPENAPI_YAML).map_err(|error| laravel::Error::new(500, error))?;

    Ok(Json(spec))
}
