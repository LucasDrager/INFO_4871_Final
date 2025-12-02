# File Service

Service is a Go-based microservice responsible for securely storing, listing, and serving user files. It sits behind the Rust authentication service and relies on JWTs (validated through the auth service’s JWKS endpoint) to ensure that each request is tied to an authenticated user. Files are kept in per-user directories within a Docker-mounted volume, making the service simple, stateless, and horizontally scalable.

The main goal of this service it to be able to handle users files independent of a typical backend structure. This allows the most important part of the application to be scaled on demand without needing to clone the whole application.  

This README explains how the code works through Go, Gorilla Mux, and JWTs to achive results.

---

## 1. What the Service Does

The Go file service is a minimal, secure, and stateless component of the broader microservices architecture. It relies on JWTs validated through JWKS, isolates user data via per-user directories, and provides essential file management endpoints.

The file service provides:

- **File uploads** via multipart/form-data
- **File downloads** for authenticated users
- **File listing** per user
- **Per-user storage isolation** (each user gets their own directory)
- **JWT-based authentication** validated against your Rust auth service’s JWKS
- **Health/ready probes** for Docker and Kubernetes orchestration
- **Graceful shutdown** to avoid corrupting in-progress file operations

The service intentionally does *not* talk to the database—it focuses entirely on safely handling files on disk. Database communication is orcistrated by the Auth Service.

---

## 2. Implemented Concepts

### **Per-User Directories**
Every file is stored under:
```
UPLOAD_DIR/<userID>/
```
The `userID` comes from the **`sub` claim** in the validated JWT. This ensures users cannot access anyone else’s files.

Directories are created on-demand inside `userDir()`.

### **JWT Validation via JWKS**
The service does not store secrets and does not know the JWT signing key.

Instead, it uses the auth service’s **JWKS endpoint** to validate signatures:
```
/.well-known/jwks.json
```
`middleware.go` manages:
- Downloading JWKS keys
- Refreshing them periodically
- Parsing bearer tokens
- Injecting verified claims into the request context

This makes the service stateless and safe for scaling.

### **Safe Filenames**
Uploads pass through `sanitizeName()` which only permits:
```
a–z, A–Z, 0–9, ., _, -
```
This prevents directory traversal attacks (`../../etc/passwd`) and ensures consistent file handling.

### **Upload Size Limits**
Uploads are capped at **50 MiB** using `http.MaxBytesReader` and enforced again during multipart parsing.

### **Graceful Shutdown**
The service listens for `os.Interrupt` and shuts down with a timeout, ensuring active file transfers complete safely.

---

## 3. Directory Structure

### **main.go**
Responsible for initialization and server lifecycle:
- Loads `.env` files
- Reads config from environment variables
- Ensures the upload directory exists
- Creates the Gorilla Mux router
- Defines health and readiness endpoints
- Creates `/api` subrouter with attached JWT middleware
- Binds the upload, download, and list handlers
- Starts HTTP server and manages graceful shutdown

This is effectively the entry point and wiring layer for the service.

### **handlers.go**
Implements the core RESTful API logic.

**Key handlers include:**
- **UploadHandler**
  - Extracts user ID from context
  - Validates multipart form data
  - Sanitizes filenames
  - Saves the file to disk

- **DownloadHandler**
  - Validates user
  - Sanitizes filename
  - Ensures the file exists under the user’s directory
  - Streams it with `http.ServeFile`

- **ListFilesHandler**
  - Reads the per-user directory
  - Returns filenames as JSON

These handlers rely on helpers from `helpers.go`.

### **helpers.go**
Provides small, reusable utilities:
- `userDir()` — Builds and creates per-user storage directories
- `sanitizeName()` — Validates safe filenames using a regular expression

This keeps security and path-handling logic centralized.

### **middleware.go**
Contains two middlewares:

##### **CORS Middleware**
Adds headers needed for browser-based clients:
- Allowed origin (configurable)
- Allowed methods
- Allowed headers
- Handles OPTIONS preflight requests automatically

##### **JWTAuthMiddleware**
Performs JWT validation:
- Loads the JWKS URL from environment
- Fetches the JWKS document
- Parses and validates incoming tokens
- Injects `jwt.MapClaims` into the request context

Handlers then retrieve user identity through the context.

### **go.mod / go.sum**
Describe module dependencies—primarily:
- Gorilla Mux for routing
- JWT + JWKS utilities
- godotenv for local development

### **Dockerfile**
Builds and runs the service using:
- A compile stage using a full Go toolchain
- A minimal runtime stage (distroless for security)

This keeps the final image small and secure.

---

## 4. API Workflow

### **Upload Flow**
1. Request arrives at `/api/upload` with a `Bearer <token>` header.
2. Middleware validates token using JWKS.
3. Handler extracts `sub` (user ID) from the claims.
4. Safely creates user directory.
5. Validates file size and multipart form.
6. Sanitizes filename.
7. Writes file to disk.
8. Returns `201 Created`.

### **Download Flow**
1. Authenticated request to `/api/download/{filename}`.
2. Middleware validates token.
3. Handler ensures filename is safe.
4. Confirms file exists in the user's directory.
5. Streams file back.

### **List Flow**
1. Authenticated request to `/api/list`.
2. Handler reads directory contents.
3. Returns JSON list of filenames.

---

## 5. Environment Variables

- `PORT` Port the service listens on
- `UPLOAD_DIR` Root upload directory mounted via Docker
- `JWKS_URL` JWKS endpoint from auth service
- `CORS_ORIGIN` Browser origin allowed by CORS