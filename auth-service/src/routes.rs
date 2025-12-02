/*
    This file defines the route handlers for the authentication service.
    It includes endpoints for health checks, user registration, login, and interactions with the file service.
    these are the functions that will be called when the corresponding HTTP routes are hit from the client.
    The actual routing (mapping of URLs to these functions) is defined in the main.rs file
*/

// axum is the web framework we use to build the HTTP server
use axum::{
    extract::{State, Path, Multipart},
    http::{StatusCode, HeaderMap},
    Json,
};
// sqlx for database queries
use sqlx::Row;
// uuid for unique user identifiers
use uuid::Uuid;
// serde_json for handling JSON data
use serde_json::Value;
// reqwest for making HTTP requests to the file service
use reqwest::Client;
// tracing for logging
use reqwest::multipart::{Form, Part};

// Importing our own modules to use in the route handlers
use crate::{
    auth::{hash_password, make_jwt, verify_password, AuthUser},
    models::{Health, LoginReq, RegisterReq, TokenRes},
    AppState,
};

// --------- Normal Rust Routes ---------

// Health check endpoints, used by docker to check if the service is alive and ready
pub async fn healthz() -> (StatusCode, Json<Health>) {
    (StatusCode::OK, Json(Health { status: "ok" }))
}

// Readiness check endpoint
pub async fn readyz(State(state): State<AppState>) -> (StatusCode, &'static str) {
    if crate::db::ping(&state.db).await {
        (StatusCode::OK, "ready")
    } else {
        (StatusCode::SERVICE_UNAVAILABLE, "starting")
    }
}

// User registration endpoint
pub async fn register(
    // State is used to access shared state like the database connection and JWT keys
    State(state): State<AppState>,
    // Json is used to extract the JSON body of the request into a RegisterReq struct
    Json(req): Json<RegisterReq>,
) -> Result<StatusCode, (StatusCode, String)> { // this notation means the function returns either a StatusCode or a tuple of (StatusCode, String) in case of an error
    // check if the password is long enough
    if req.password.len() < 8 {
        return Err((StatusCode::BAD_REQUEST, "password too short".into()));
    }
    // hash the password using our auth module
    let hash = hash_password(&req.password).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    // insert the new user into the database
    // if the email is already registered, return a conflict error
    let rec = sqlx::query(
        r#"
        INSERT INTO auth.users (email, password_hash)
        VALUES ($1, $2)
        RETURNING id
        "#,
    )
    .bind(&req.email)
    .bind(&hash)
    .fetch_one(&state.db)
    .await
    // map database errors to appropriate HTTP status codes
    .map_err(|e| {
        if let sqlx::Error::Database(db) = &e {
            if db.constraint() == Some("users_email_key") {
                return (StatusCode::CONFLICT, "email already registered".into());
            }
        }
        (StatusCode::INTERNAL_SERVER_ERROR, format!("db error: {e}"))
    })?;
    // we don't actually need to return the user ID, but we can log it for debugging
    let _id: Uuid = rec.get("id");
    // return a 201 Created status code on success
    Ok(StatusCode::CREATED)
}

// User login endpoint
pub async fn login(
    // State is used to access shared state like the database connection and JWT keys
    State(state): State<AppState>,
    // Json is used to extract the JSON body of the request into a LoginReq struct
    Json(req): Json<LoginReq>,
) -> Result<Json<TokenRes>, (StatusCode, String)> { // once again, we return either a Json<TokenRes> on success or a tuple of (StatusCode, String) on error
    // query the database for a user with the given email
    let rec = sqlx::query(
        r#"SELECT id, email, password_hash FROM auth.users WHERE email = $1 LIMIT 1"#,
    )
    .bind(&req.email)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("db error: {e}")))?;

    // if no user is found, return an unauthorized error
    let Some(row) = rec else {
        return Err((StatusCode::UNAUTHORIZED, "invalid credentials".into()));
    };

    // extract the user ID, email, and password hash from the database record
    let uid: Uuid = row.get("id");
    let email: String = row.get("email");
    let hash: String = row.get("password_hash");

    // verify the provided password against the stored hash
    if !verify_password(&hash, &req.password) {
        return Err((StatusCode::UNAUTHORIZED, "invalid credentials".into()));
    }

    // create a JWT token for the authenticated user
    let token = make_jwt(&state.keys, &state.cfg.jwt_issuer, &state.cfg.jwt_audience, uid, email)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    // return the token in the response
    Ok(Json(TokenRes { token }))
}

// Endpoint to get the current authenticated user's info
pub async fn me(_auth: AuthUser) -> StatusCode {
    StatusCode::OK
}

// Helper function to create an internal JWT for service-to-service communication
async fn make_internal_token(
    state: &AppState,
    user: &AuthUser,
) -> Result<String, (StatusCode, String)> {
    make_jwt(
        &state.keys,
        &state.cfg.jwt_issuer,
        &state.cfg.jwt_audience,
        user.user_id,
        user.email.clone(),
    )
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("failed to create internal jwt: {e}")))
}

// --------- Go BFF Routes ---------
// These routes are used by the Go BFF to interact with the file service on behalf of the authenticated user
// They make HTTP requests to the file service, passing along a JWT for authentication

// Endpoint to list files for the authenticated user
pub async fn files_list(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Value>, (StatusCode, String)> {
    // Create a new HTTP client
    let client = Client::new();

    // Create an internal JWT token for the file service
    let token = make_internal_token(&state, &user).await?;

    // Build the URL for the file service list endpoint
    let url = format!("{}/list", state.cfg.file_service_base_url); // this will be something like "http://file-service:8080/api/list" and it comes from the AppConfig and .env vars

    // Make a GET request to the file service with the JWT token in the Authorization header
    let resp = client
        .get(&url)
        .bearer_auth(token)
        .send()
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("file-service request failed: {e}")))?;
    // Check the response status and read the body
    let status = resp.status();
    // Read the response body as text
    let body = resp
        .text()
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("file-service read failed: {e}")))?;

    // If the file service returned an error status, return a bad gateway error
    if !status.is_success() {
        return Err((
            StatusCode::BAD_GATEWAY,
            format!("file-service returned {status}: {body}"),
        ));
    }
    
    // Parse the response body as JSON
    let json: Value = serde_json::from_str(&body)
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("invalid JSON from file-service: {e}")))?;

    // Return the JSON response from the file service
    Ok(Json(json))
}

// Endpoint to upload a file for the authenticated user
pub async fn files_upload(
    State(state): State<AppState>,
    user: AuthUser,
    mut multipart: Multipart,
) -> Result<StatusCode, (StatusCode, String)> {
    // Create a new HTTP client
    let client = Client::new();

    // Create an internal JWT token for the file service
    let token = make_internal_token(&state, &user).await?;

    // using a multipart form to send the file data to the file service
    let mut form = Form::new();

    // Rebuild the multipart form for Go
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, format!("bad multipart: {e}")) )?
    {
        // Get the field name, file name, and data
        let name = field.name().unwrap_or("file").to_string();
        // The file name is optional, so we handle it as an Option<String>
        let file_name = field.file_name().map(|s| s.to_string());
        // Read the field data as bytes
        let data = field
            .bytes()
            .await
            .map_err(|e| (StatusCode::BAD_REQUEST, format!("read multipart field failed: {e}")))?;

        // Create a multipart part with the field data
        let mut part = Part::bytes(data.to_vec());
        // If a file name is provided, include it in the part
        if let Some(fname) = file_name {
            part = part.file_name(fname);
        }
        // Add the part to the form with the field name
        form = form.part(name, part);
    }

    // Build the URL for the file service upload endpoint
    let url = format!("{}/upload", state.cfg.file_service_base_url);

    // Make a POST request to the file service with the JWT token and multipart form data
    let resp = client
        .post(&url)
        .bearer_auth(token)
        .multipart(form)
        .send()
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("file-service upload failed: {e}")))?;

    // Check the response status
    if resp.status().is_success() {
        // Return no content status on success
        Ok(StatusCode::NO_CONTENT)
    } else {
        // Error from file service, read the response body for details
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        Err((
            StatusCode::BAD_GATEWAY,
            format!("file-service upload {status}: {body}"),
        ))
    }
}

// Endpoint to download a file for the authenticated user
pub async fn files_download(
    State(state): State<AppState>,
    user: AuthUser,
    Path(filename): Path<String>,
) -> Result<(HeaderMap, Vec<u8>), (StatusCode, String)> {
    // HTTP client for talking to the file-service
    let client = Client::new();

    // Create an internal JWT that the Go file-service will accept
    let token = make_internal_token(&state, &user).await?;

    // Build the URL to the Go file-service /api/download endpoint
    // file_service_base_url should be like: "http://file-service:8080/api"
    let url = format!("{}/download/{}", state.cfg.file_service_base_url, filename);

    // Call the file-service with the JWT in Authorization header
    let resp = client
        .get(&url)
        .bearer_auth(token)
        .send()
        .await
        .map_err(|e| {
            (
                StatusCode::BAD_GATEWAY,
                format!("file-service download failed: {e}"),
            )
        })?;

    let status = resp.status();

    // Copy over relevant headers (content-type, content-disposition)
    let mut headers = HeaderMap::new();
    if let Some(ct) = resp.headers().get(axum::http::header::CONTENT_TYPE) {
        headers.insert(axum::http::header::CONTENT_TYPE, ct.clone());
    }
    if let Some(cd) = resp
        .headers()
        .get(axum::http::header::CONTENT_DISPOSITION)
    {
        headers.insert(axum::http::header::CONTENT_DISPOSITION, cd.clone());
    }

    // Read the body as bytes
    let body_bytes = resp
        .bytes()
        .await
        .map_err(|e| {
            (
                StatusCode::BAD_GATEWAY,
                format!("file-service read failed: {e}"),
            )
        })?;

    // If file-service returned an error status, surface that as a 502 with details
    if !status.is_success() {
        let body_str = String::from_utf8_lossy(&body_bytes);
        return Err((
            StatusCode::BAD_GATEWAY,
            format!("file-service download {status}: {body_str}"),
        ));
    }

    // On success, return headers + raw bytes.
    // Axum will default to 200 OK for (HeaderMap, Vec<u8>).
    Ok((headers, body_bytes.to_vec()))
}
