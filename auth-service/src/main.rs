/*
    This is the main entry point for the auth service.
    It sets up the configuration, logging, database connection, JWT keys, and the HTTP server with routes.

    The service provides endpoints for user registration, login, and authentication.
    It also includes health check endpoints and file-related routes. Think of this as the app.js file in a Node.js app.
    The actual route handlers are defined in the routes module.
*/

// Modules - these are the different parts of the application that are organized into separate files
// We have to import these file like pyton imports to use the code defined in them
mod auth; // auth module for JWT handling
mod db; // db module for database connection
mod models; // models module for data structures
mod routes; // routes module for HTTP route handlers

// External crates - these are libraries that we use to help with various tasks
// std is the Rust standard library
use std::{net::SocketAddr, sync::Arc};

// axum is the web framework we use to build the HTTP server
use axum::{
    http, // http::Method, http::HeaderValue, http::header
    routing::{get, post},
    Extension, Router,
};

// dotenvy is used to load environment variables from a .env file
use dotenvy::dotenv;
// modules for JWT handling
use models::AppConfig;
// tower_http is used for CORS and tracing
use tower_http::{cors::{Any, CorsLayer}, trace::TraceLayer};
// tracing is used for logging
use tracing_subscriber::EnvFilter;

// Importing our own modules to use in main
use crate::{auth::Keys, db::Db};
use crate::routes::{files_list, files_upload, healthz};

// Base64 encoding for the RSA keys
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};

// RSA key handling
use rsa::{
    pkcs8::{DecodePrivateKey, EncodePublicKey},
    traits::PublicKeyParts,
    RsaPrivateKey,
};

// tokio is the async runtime we use to run our server
use tokio;

// AppState holds shared state for the application, like the database connection and JWT keys
#[derive(Clone)]
pub struct AppState {
    pub db: Db,
    pub keys: Arc<Keys>,
    pub cfg: AppConfig,
}

#[tokio::main]
// The main function is the entry point of the application
async fn main() -> anyhow::Result<()> {
    // --- Logging ---
    dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("axum=info".parse()?))
        .init();

   // --- Config ---
    let jwt_secret__ = if let Ok(path) = std::env::var("JWT_PRIVATE_KEY_FILE") {
        std::fs::read_to_string(path)?
    } else {
        std::env::var("JWT_SECRET").expect("either JWT_PRIVATE_KEY or JWT_SECRET must be set")
    };

    let cfg = AppConfig {
        port: std::env::var("PORT")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(8080),
        database_url: std::env::var("DATABASE_URL").expect("DATABASE_URL is required"),
        jwt_issuer: std::env::var("JWT_ISSUER").unwrap_or_else(|_| "auth-service".to_string()),
        jwt_audience: std::env::var("JWT_AUDIENCE").unwrap_or_else(|_| "file-service".to_string()),
        jwt_secret: jwt_secret__,
        cors_origin: std::env::var("CORS_ORIGIN").ok(),
        file_service_base_url: std::env::var("FILE_SERVICE_BASE_URL")
            .unwrap_or_else(|_| "http://file-service:8081/api".to_string()),
    };

    // --- JWT keys (RS256) ---
    // cfg.jwt_secret is a PKCS#8 *private* key PEM
    let rsa_priv = RsaPrivateKey::from_pkcs8_pem(&cfg.jwt_secret)
        .expect("valid PKCS#8 RSA private key");

    let rsa_pub = rsa_priv.to_public_key();

    // public key PEM for DecodingKey / JWKS
    let pub_pem = rsa_pub
        .to_public_key_pem(rsa::pkcs8::LineEnding::LF)
        .expect("public key PEM");

    // Encoding uses *private* key
    let enc = jsonwebtoken::EncodingKey::from_rsa_pem(cfg.jwt_secret.as_bytes())
        .expect("JWT_SECRET must be RSA private key PEM for RS256");

    // Decoding uses *public* key
    let dec = jsonwebtoken::DecodingKey::from_rsa_pem(pub_pem.as_bytes())
        .expect("public key PEM must be decodable for RS256");

    // Build JWKS fields from the RSA *public* key
    let n_b64 = URL_SAFE_NO_PAD.encode(rsa_pub.n().to_bytes_be());
    let e_b64 = URL_SAFE_NO_PAD.encode(rsa_pub.e().to_bytes_be());

    // Key ID is the blake3 hash of the public key DER
    let pub_der = rsa_pub
        .to_public_key_der()
        .expect("public key DER")
        .as_bytes()
        .to_vec();
    let kid = blake3::hash(&pub_der).to_hex().to_string();

    let keys = Arc::new(Keys { enc, dec, kid, n_b64, e_b64 });

    // --- DB ---
    let db = db::connect(&cfg.database_url).await?;

    // --- State ---
    let state = AppState {
        db,
        keys: keys.clone(),
        cfg: cfg.clone(),
    };

    // --- CORS ---
    let cors = if let Some(origin) = &cfg.cors_origin {
        CorsLayer::new()
            .allow_origin(origin.parse::<http::HeaderValue>().expect("valid CORS_ORIGIN"))
            .allow_methods([http::Method::GET, http::Method::POST, http::Method::OPTIONS])
            .allow_headers([http::header::AUTHORIZATION, http::header::CONTENT_TYPE])
    } else {
        CorsLayer::new()
            .allow_origin(Any)
            .allow_methods([http::Method::GET, http::Method::POST, http::Method::OPTIONS])
            .allow_headers([http::header::AUTHORIZATION, http::header::CONTENT_TYPE])
    };

    // --- Router ---
    let app = Router::new()
        .route("/healthz", get(routes::healthz))
        .route("/readyz", get(routes::readyz))
        .route("/auth/register", post(routes::register))
        .route("/auth/login", post(routes::login))
        .route("/auth/me", get(routes::me))
        .route("/files/list", get(routes::files_list))
        .route("/files/upload", post(routes::files_upload))
        .route("/files/download/:filename", get(routes::files_download)) 
        .merge(auth::jwks_router(keys.clone()))
        .layer(Extension(keys.clone()))
        .layer(Extension(cfg.clone()))
        .with_state(state)
        .layer(TraceLayer::new_for_http())
        .layer(cors);

    let addr = SocketAddr::from(([0, 0, 0, 0], cfg.port));
    tracing::info!("listening on http://{addr}");
    axum::serve(tokio::net::TcpListener::bind(addr).await?, app).await?;
    Ok(())
}