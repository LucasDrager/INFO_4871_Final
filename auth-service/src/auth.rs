/* 
    This file contains the gerneral logic for authentication and authorization
    For authentication I'll be using JWTs (JSON Web Tokens), hashing passwords, and extraction.
*/

// ----------- Imports (crates) pulled from toml -----------
// std for standard library features like time duration and synchronization primitives.
use std::sync::Arc;

// argon2 for password hashing, verification, and salting. Argon2 is a modern
// and secure hashing algorithm designed to protect against various types of attacks.
use argon2::{
    password_hash::{Error as PHError, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};

// Axum is a web application framework for building APIs in Rust.
// Axum parts for working with HTTP request parts.
// Parts represent the components of an HTTP request, such as headers and body.
use axum::{
    async_trait,
    extract::FromRequestParts,
    http::{header, request::Parts, StatusCode},
    Json,
};

// jsonwebtoken for creating and verifying JWTs, which are used for secure
// transmission of information between parties as a JSON object.
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};

// OsRng is a random number generator that uses the operating system's source of randomness.
use rand::rngs::OsRng;

// Serde is a framework for serializing and deserializing Rust data structures efficiently and generically.
use serde::{Deserialize, Serialize};

// Time crate for handling time-related operations, such as setting token expiration times.
use time::{Duration, OffsetDateTime};

// uuid crate for generating and handling UUIDs (Universally Unique Identifiers).
use uuid::Uuid;

// importing local modules
use crate::models::AppConfig;


// ---------- Keys & JWKS ----------

// Keys struct holds the encoding and decoding keys for JWTs.
// Represents a set of cryptographic keys and related metadata for JWT authentication.
#[derive(Clone)] // Allows Keys to be duplicated easily.\
// #[derive()] means we can create multiple instances of Keys with the same values. Rust uses this notation to automatically generate code for cloning the struct.
pub struct Keys {
    pub enc: EncodingKey,   // Used to sign (encode) JWT tokens.
    pub dec: DecodingKey,   // Used to verify (decode) JWT tokens.
    pub kid: String,        // Key ID: uniquely identifies which key was used.
    pub n_b64: String,      // Base64-encoded modulus (n) for RSA public key.
    pub e_b64: String,      // Base64-encoded exponent (e) for RSA public key.
}

// Minimal JWK/JWKS (for Go)
// Jwk struct represents a single JSON Web Key (JWK) for RSA public keys.
// This is used to expose the public key in JWKS format for clients to verify JWTs.
#[derive(Serialize)]
pub struct Jwk<'a> { // Lifetime parameter 'a allows the struct to hold references to string slices. ' is a common convention for lifetimes in Rust.
    pub kty: &'a str,      // Key type (e.g., "RSA")
    pub alg: &'a str,      // Algorithm (e.g., "RS256")
    #[serde(rename = "use")]
    pub use_: &'a str,     // Intended use ("sig" for signature)
    pub kid: String,       // Key ID (unique identifier for the key)
    pub n: String,         // Base64-encoded modulus of the RSA public key
    pub e: String,         // Base64-encoded exponent of the RSA public key
}

// Jwks struct represents a JSON Web Key Set, which is a collection of JWKs.
#[derive(Serialize)]
pub struct Jwks<'a> {
    pub keys: Vec<Jwk<'a>>,
}

// ---------- Claims ----------

// Claims struct represents the data stored in the JWT.
// It includes the subject (user id or email), expiration time, and issued at time.
#[derive(Serialize, Deserialize)]
pub struct Claims {
    pub sub: Uuid,
    pub email: String,
    pub iss: String,
    pub aud: String,
    pub iat: i64,
    pub exp: i64,
    pub kid: String,
}
// Implement a constructor for Claims
impl Claims {
    pub fn new(sub: Uuid, email: String, iss: String, aud: String, kid: String, ttl: Duration) -> Self {
        let now = OffsetDateTime::now_utc();
        Self {
            sub,
            email,
            iss,
            aud,
            iat: now.unix_timestamp(),
            exp: (now + ttl).unix_timestamp(),
            kid,
        }
    }
}

// ---------- Password helpers ----------

// Hash a password using Argon2 algorithm.
pub fn hash_password(plain: &str) -> Result<String, PHError> {
    // Generate a random salt for hashing
    let salt = SaltString::generate(&mut OsRng);
    // Create Argon2 hasher instance
    let argon2 = Argon2::default();
    // Hash the password with the generated salt
    let ph = argon2.hash_password(plain.as_bytes(), &salt)?.to_string();
    Ok(ph)
}

// Verify a password against a stored Argon2 hash.
pub fn verify_password(hash: &str, plain: &str) -> bool {
    // Create Argon2 hasher instance
    let argon2 = Argon2::default();
    // Parse the stored password hash
    if let Ok(parsed) = PasswordHash::new(hash) {
        // Verify the provided password against the stored hash
        return argon2.verify_password(plain.as_bytes(), &parsed).is_ok();
    }
    // If parsing fails, return false
    false
}

// ---------- Auth extractor ----------

// Extractor that validates Authorization: Bearer <JWT>
#[derive(Clone, Debug)]
pub struct AuthUser {
    pub user_id: Uuid,
    pub email: String,
}

// Create a JWT for a given subject with a specified time-to-live (ttl).
pub fn make_jwt(keys: &Keys, iss: &str, aud: &str, uid: Uuid, email: String) -> anyhow::Result<String> {
    // Create claims with the provided information and a TTL of 60 minutes
    let claims = Claims::new(uid, email, iss.to_string(), aud.to_string(), keys.kid.clone(), Duration::minutes(60));
    // Create a JWT header specifying the algorithm and key ID
    let mut header = Header::new(Algorithm::RS256);
    // Set the key ID in the header to match the one used for signing
    header.kid = Some(keys.kid.clone());
    // Encode the claims into a JWT using the encoding key
    Ok(encode(&header, &claims, &keys.enc)?)
    // The encode function returns a Result, so we use the ? operator to propagate errors.
}



/*
    Fair warning this next part is really complicated in my opinion. The basics of it all is that were using axum and the predefined structs and traits
    to create an extractor that will pull the JWT from the Authorization header, decode it, and return an AuthUser struct if it's valid.
    If the JWT is missing or invalid, it will return an error with the appropriate status code and message.

    The FromRequestParts trait is used to define how to extract an AuthUser from the request parts.
    This allows us to use AuthUser as an extractor in our route handlers, and it will automatically handle the extraction and validation of the JWT for us.

    The async_trait macro allows us to write async functions in traits, which is necessary for Axum extractors.
    The FromRequestParts trait is used to define how to create an AuthUser from the request parts. This is where we pull the JWT from the Authorization header, decode it, and return an AuthUser struct if it's valid.
    If the JWT is missing or invalid, it will return an error with the appropriate status code and message.

    To understand more I'd look at these resources:
    - https://docs.rs/jwt/latest/jwt/
    - https://blog.logrocket.com/jwt-authentication-in-rust/
    - https://www.shuttle.dev/blog/2024/02/21/using-jwt-auth-rust
    - https://www.youtube.com/watch?v=p2ljQrRl0Mg
*/

#[async_trait] // The async_trait macro allows us to write async functions in traits, which is necessary for Axum extractors.
// impl is used to define how to create an AuthUser from the request parts.
// S is the state type, which must be Send and Sync for thread safety.
impl<S> FromRequestParts<S> for AuthUser
// Where S is the state type that must be Send and Sync for thread safety. This is a common requirement for types used in async contexts.
// The Rejection type is a tuple of StatusCode and String, which will be returned if the extraction fails.
// Rust is a statically typed language, so we need to specify the types of the state and the rejection.
where
    S: Send + Sync,
{
    type Rejection = (StatusCode, String);
    // The from_request_parts function is called to extract an AuthUser from the request parts.
    // It is async because it may involve I/O operations, such as reading from the request extensions.
    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        // Pull what we need from request extensions (set in main via .layer(Extension(...)))
        let keys = parts
            // Get the Keys from the request extensions. This is where we store our encoding and decoding keys.
            .extensions
            // The get method returns an Option, so we use ok_or to convert it to a Result. If the keys are missing, we return an internal server error.
            .get::<Arc<Keys>>()
            // Clone the keys to avoid borrowing issues. This allows us to use the keys without worrying about lifetimes.
            .ok_or((StatusCode::INTERNAL_SERVER_ERROR, "keys missing".into()))?
            // Clone the Arc to get a new reference to the keys. This is necessary because we need to use the keys in this function.
            .clone();

        // Get the AppConfig from the request extensions. This contains configuration values like the JWT audience and issuer.
        let cfg = parts
            .extensions
            .get::<AppConfig>()
            .ok_or((StatusCode::INTERNAL_SERVER_ERROR, "config missing".into()))?
            .clone();

        // Authorization: Bearer <token>S
        let auth = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or((StatusCode::UNAUTHORIZED, "missing Authorization".into()))?
            .to_string();

        // Check if the Authorization header starts with "Bearer " and extract the token.
        let token = auth
            .strip_prefix("Bearer ")
            .ok_or((StatusCode::UNAUTHORIZED, "invalid scheme".into()))?;

        // Set up validation for the JWT. We specify the algorithm, audience, issuer, and that we want to validate the expiration time.
        let mut val = Validation::new(Algorithm::RS256);
        // Specify the algorithm used for signing the JWT. RS256 is a common choice for RSA keys.
        val.set_audience(&[cfg.jwt_audience.clone()]);
        // Specify the expected audience for the JWT. This should match the value set when the token was created.
        val.set_issuer(&[cfg.jwt_issuer.clone()]);
        // Enable validation of the token's expiration time. This ensures that expired tokens are rejected.
        val.validate_exp = true;

        // Decode the JWT using the decoding key and the validation settings.
        // If the token is invalid, we return an unauthorized error with the reason.
        let data = decode::<Claims>(token, &keys.dec, &val)
            // The decode function returns a Result, so we use the ? operator to propagate errors.
            .map_err(|e| (StatusCode::UNAUTHORIZED, format!("invalid token: {e}")))?;

        // If the token is valid, we create an AuthUser with the user ID and email from the claims.
        Ok(AuthUser { user_id: data.claims.sub, email: data.claims.email })
    }
}

// ---------- Routes/util ----------

// Route to serve the JWKS (JSON Web Key Set) for clients to verify JWTs.
// This route will return the public key in JWKS format, which clients can use to verify the JWTs issued by this service.
pub fn jwks_router(keys: Arc<Keys>) -> axum::Router<crate::AppState> {
    // Use the get method to define a route for the JWKS endpoint.
    use axum::routing::get;
    // Create a new router and define the route for the JWKS endpoint.
    axum::Router::new().route(
        "/.well-known/jwks.json",
        // The handler for this route is an async closure that returns the JWKS.
        get(move || {
            let k = keys.clone();
            async move {
                let jwk = Jwk {
                    kty: "RSA",
                    alg: "RS256",
                    use_: "sig",
                    kid: k.kid.clone(),
                    n: k.n_b64.clone(),
                    e: k.e_b64.clone(),
                };
                // Return the JWKS as JSON. The Jwks struct contains a vector of Jwk, which allows for multiple keys if needed.
                Json(Jwks { keys: vec![jwk] })
            }
        }),
    )
}