use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Jwt {
    #[env("JWT_SECRET", required)]
    pub secret: String,
}

#[derive(Debug, Clone, Section)]
pub struct SurveySecurity {
    #[env("SURVEY_HMAC_SECRET", required)]
    pub hmac_secret: String,
}
