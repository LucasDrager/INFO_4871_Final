# Frontend Service

This frontend is a React + Vite single‑page application (SPA) that provides the user interface for the file‑sharing system. It communicates with the Rust auth service to authenticate users and with the Go file service to upload, list, and download files. All secure requests pass through the JWT‑aware `AuthContext`, which handles token storage and authenticated fetch calls.

This README explains the structure and concepts how this project uses JavaScript/React in combination with it's other services

---

## 1. What the Frontend Does

This React SPA is the user-facing part of the file-sharing system. It manages authentication, protects secure routes, and provides clean UI components for interacting with the file microservice. Through `AuthContext` and environment-configured API base URLs, it stays decoupled from backend internals while providing a smooth, reactive user experience.

The frontend handles:

- **User authentication** (sending login & registration to auth)
- **Secure communication** with backend services using JWTs
- **File management UI** (return upload, list, download to user)
- **Client-side routing** with protected routes
- **Persistent login** using `localStorage`

At runtime:
1. Users authenticate against the Rust service.
2. The frontend stores the returned JWT.
3. All file interactions go to the Go service through `authFetch`, which injects the JWT.
4. The Go service validates the token using JWKS and maps file operations to the user’s folder.

---

## 2. Directory Structure / Implemented Concepts

### **`src/main.jsx`**
This is the entry point of the entire application. It:
- Renders the React tree
- Wraps everything in `BrowserRouter` for navigation
- Wraps in `AuthProvider` to provide authentication state globally
- Loads Bootstrap for styling

It’s the root of the component hierarchy.

---

### **`src/App.jsx`** 
Defines all application routes using `react-router-dom`:
- `/login` → `LoginPage`
- `/register` → `RegisterPage`
- `/` → protected dashboard (`FilesDashboard`)
- `/about`, `/info` → additional pages
- `*` → fallback redirect to `/`

Also defines **`PrivateRoute`**, which:
- Waits for token verification (`initializing`)
- Redirects unauthenticated users to `/login`
- Allows authenticated users to access protected components

This ensures secure page-level access control.

---

### **`src/auth/AuthContext.jsx`** 
Centralized authentication logic. It manages:

#### **Token lifecycle**
- Loads token from `localStorage` on startup
- Verifies token by calling `/auth/me`
- Provides `login()` & `logout()` helpers

#### **`authFetch` wrapper**
All components use `authFetch(url, options)` to make backend requests. It:
- Automatically attaches `Authorization: Bearer <token>`
- Throws an error if no token is available

This keeps backend communication consistent and secure.

#### **Context values**
- `token`
- `isAuthenticated`
- `initializing`
- `login` / `logout`
- `authFetch`

These are used throughout the app to manage state and protect routes.

---

### **`src/api/auth.js`** 
Thin wrapper around the Rust auth service.

Defines:
- `registerUser(email, password)` — calls `/auth/register`
- `loginUser(email, password)` — calls `/auth/login` and returns the JWT
- `verifyToken(token)` — calls `/auth/me` to confirm the token is still valid

Contains generic `handleResponse()` logic for dealing with API responses, including cases where costomized logic exists for the backend.

Reads backend URL from:
```
VITE_AUTH_BASE_URL
```

---

### **`src/auth/LoginPage.jsx`**
Presents the login form.
- Collects email & password
- Calls `login(email, password)` from `AuthContext`
- On success, navigates to `/`

Handles:
- Form validation
- UI feedback (errors, loading states)

---

### **`src/auth/RegisterPage.jsx`**
Registration form for new accounts.
- Validates passwords match
- Calls `registerUser()`
- Automatically logs the user in after successful registration
- Redirects to dashboard

Shows success/error UI feedback.

---

### **`src/files/FilesDashboard.jsx`**
The main authenticated area.

Responsible for:
- Loading the user’s file list (`GET /list`)
- Uploading new files (`POST /upload`)
- Downloading files (`GET /download/{name}`)

All requests are made via `authFetch`, ensuring that:
- JWT is attached
- Backend can map requests to the user’s folder

Also manages UI state:
- Loading spinners
- Upload success/error messages
- File table with actions

Reads Go service endpoint from:
```
VITE_FILE_API_BASE
```

---

### **`Dockerfile`**

It performs a multi-stage build:
1. Node image runs `npm run build` to compile the SPA
2. Nginx image serves the static `dist/` folder in production

This produces a lightweight, production-ready container.

---

## 3. Environment Variables

Vite exposes only variables that start with `VITE_`.

| Variable | Description |
|---------|-------------|
| `VITE_AUTH_BASE_URL` | Base URL for Rust auth service |
| `VITE_FILE_API_BASE` | Base URL for Go file service |

Docker Compose injects variables.

---

## 4. Frontend Workflow

### **Authentication Flow**
1. User submits login form
2. Rust service validates credentials
3. Rust service returns JWT
4. Frontend stores token in context + localStorage
5. `PrivateRoute` unlocks the dashboard

Token is revalidated on page reload using `/auth/me`.

### **File Operations (Go service)**
All file operations are sent via `authFetch`:
- Fetch list of filenames
- Upload multipart file
- Download file as Blob

The Go service validates the JWT via JWKS and binds the `sub` claim to the user directory.
