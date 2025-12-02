/*
    This file defines the data models used in the authentication service.
    It includes the User model, request and response structures for registration and login.
*/

// serde is used for serializing and deserializing data structures
use serde::{Deserialize, Serialize};
// uuid for unique user identifiers
use uuid::Uuid;
// time crate for handling date and time
use time::OffsetDateTime;

// User model representing a user in the system
#[derive(sqlx::FromRow, Serialize)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    pub created_at: OffsetDateTime,
}

// Request structure for user registration
#[derive(Deserialize)]
pub struct RegisterReq {
    pub email: String,
    pub password: String,
}

// Request structure for user login
#[derive(Deserialize)]
pub struct LoginReq {
    pub email: String,
    pub password: String,
}

// Response structure for returning JWT token
#[derive(Serialize)]
pub struct TokenRes {
    pub token: String,
}

// Application configuration structure
#[derive(Clone)]
pub struct AppConfig {
    pub port: u16,
    pub database_url: String,
    pub jwt_issuer: String,
    pub jwt_audience: String,
    pub jwt_secret: String, // RSA private key PEM
    pub cors_origin: Option<String>,
    pub file_service_base_url: String, // "http://file-service:8080/api"
}

// Health check response structure
#[derive(Serialize)]
pub struct Health {
    pub status: &'static str,
}
