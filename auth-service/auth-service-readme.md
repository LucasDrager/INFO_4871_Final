# Auth Service

This Auth Service is a Rust/Axum microservice responsible for user registration, login, password hashing, and generating/validating JSON Web Tokens (JWTs). It acts as the authentication authority for the entire file‑sharing system, issuing signed tokens that downstream services (like the file‑service) can verify using published JWKS keys.

This document explains conceptually how the service works without requiring deep Rust or JWT expertise.

The goal of this micro-service is to reduce overhead when it comes to running auth and file serving simultaneously. This way, one monothic structure doesn't have to be created every time there is a higher demand for services. It also allows us to remove the user from internal logic by letting rust handle transactions between users and their data. 

---

## 1. What This Service Does

This auth service provides secure, isolated identity management for the file‑sharing system. It uses modern cryptography, standard web‑auth workflows, and a microservices‑friendly JWT model. Because tokens are issued and validated using RSA keys and exposed through JWKS, the service is compatible with any downstream component capable of verifying RS256 signatures.

This README provides a conceptual overview without digging through the internals of each Rust module.

The auth service provides:

- **User registration** (storing hashed passwords in PostgreSQL)
- **User login** (verifying credentials and issuing JWTs)
- **Token validation** (via an extractor used internally)
- **JWKS endpoint** so other services can validate tokens
- **Proxy routes** for communicating with the file service securely

It is designed for a microservices architecture: each service remains independent, and authentication flows through signed tokens instead of shared sessions.

---

## 2. Implemented Concepts 

### **Password Hashing (Argon2)**
When a user registers, their plaintext password is *never stored*. Instead, it is transformed into a secure hash using **Argon2**, a modern password hashing algorithm. This ensures that even if the database were compromised, raw passwords remain protected.

### **JWT (JSON Web Token)**
JWTs are signed tokens that encode user identity. After login, the service issues a JWT containing:

- user ID
- user email
- issuer, audience
- creation & expiration timestamps

These are signed using **RS256 (RSA public/private key cryptography)**. The auth service keeps the **private key** and publishes the **public key** via a JWKS endpoint. Other services use the public key to validate the token’s signature.

### **JWKS (JSON Web Key Set)**
A JWKS is simply a JSON document containing public keys. The endpoint:
```
/.well-known/jwks.json
```
lets other services verify incoming JWTs without sharing secrets.

### **Service-to-Service Identity**
When forwarding a request to the file service, the auth service generates a *new* JWT scoped specifically for that outgoing request. This prevents the frontend from directly communicating with internal services. The isolation of services this way pervents malcious behavior since the only user allowed to make requests to the file system is the backend.

---

## 3. Directory Structure

### **main.rs**
Responsible for:
- loading environment variables
- initializing RSA keys for signing tokens
- connecting to the PostgreSQL database
- configuring CORS and logging
- constructing Axum routes

This file is where the service boots and all other modules come together.

### **auth.rs**
Contains all authentication logic:
- hashing and verifying passwords with Argon2
- building JWT claim objects
- signing tokens with RS256
- exposing the JWKS endpoint
- `AuthUser` extractor, which:
  - reads `Authorization: Bearer <token>`
  - verifies signature, issuer, audience, expiration
  - injects the authenticated user into handlers

This module encapsulates everything related to identity and token security.

### **routes.rs**
Defines the HTTP API:

**Auth routes**
- `POST /auth/register` — creates a new user
- `POST /auth/login` — authenticates a user and returns a JWT
- `GET /auth/me` — simple check to confirm token validity

**Health routes**
- `/healthz` — liveness
- `/readyz` — checks database connection

**File service proxy routes**
- `GET /files/list`
- `POST /files/upload`
- `GET /files/download`

These make authenticated calls to the file service by minting a fresh JWT.

### **db.rs**
Handles the database connection using SQLx. Contains:
- initialization of the connection pool
- a `ping()` method used by readiness checks

### **models.rs**
Defines data transfer objects (DTOs) used for:
- request validation
- JSON responses
- service configuration

This keeps type definitions consistent across routes.

### **Cargo.toml**
Manages dependencies. This includes:
- Axum + Tower (HTTP framework)
- SQLx (DB layer)
- Argon2 (security)
- jsonwebtoken, rsa, blake3 (token signing)
- Reqwest (outgoing HTTP client)

### **Dockerfile**
Uses a multi‑stage build:
1. Build the Rust binary in a larger "builder" image
2. Copy the optimized binary into a minimal Debian runtime

This keeps the final container small and fast.

---

## 4. How the API Works

### **Registration Flow**
1. Client sends email/password
2. Password is hashed using Argon2
3. Hash + email are stored in the database
4. A success message is returned

### **Login Flow**
1. Client sends email/password
2. Service loads the stored password hash
3. Hashes the incoming password using the same parameters
4. If they match → create a JWT signed with RS256
5. Return token to the client

### **Token Validation (`AuthUser`)**
Every protected route attaches an `AuthUser` extractor. It:
- checks authorization header
- decodes JWT
- verifies signature
- ensures issuer/audience match
- ensures the token is not expired

If valid, the handler receives the authenticated user.

### **File-Service Proxying**
To avoid exposing internal service URLs directly:
- Auth service accepts the frontend request
- Auth service mints a *new internal‑use JWT*
- Auth service calls the file service on the user’s behalf
- Response is returned to the client

This protects the internal network and enforces that only known users interact with downstream services.

---

## 5. Environment Variables

- `PORT` — what port the service listens on
- `DATABASE_URL` — connection string to Postgres
- `JWT_PRIVATE_KEY_FILE` or `JWT_SECRET` — RSA private key
- `JWT_ISSUER`, `JWT_AUDIENCE` — for identifying tokens
- `CORS_ORIGIN` — frontend URL
- `FILE_SERVICE_BASE_URL` — where proxy routes forward

An example key can be generated with:
```
openssl genpkey -algorithm RSA -out jwt.pem -pkeyopt rsa_keygen_bits:2048
```