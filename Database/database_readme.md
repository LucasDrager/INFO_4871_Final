# Database

This directory contains the full PostgreSQL setup for the file‑sharing system. The database is initialized automatically when the Docker Compose stack first starts, using SQL scripts in `Database/init`. These scripts create schemas, tables, roles, privileges, and indexes that support both backend microservices.

All information that is not file related content is stored in the Postgres database. While postgres is cabable of storing files it requires understanding of TOAST (The Oversized-Attribute Storage Technique) or large object facility. Both of which can ad performance issue to queries. For this project I opted to store files' meta data for retreval from disk. This way go can handle data transfer at scale without putting pressure on the database to return large files every query.

---

## 1. Overview

This PostgreSQL setup is designed for clarity, maintainability, and least‑privilege access across two backend services. By splitting data into schemas, creating separate service accounts, and using cascading foreign keys, the system remains consistent even as files or users are added, removed, or extended with new features.

This README providesunderstanding needed to modify or inspect the database. The database is designed around two principles:

### **(1) Split by responsibility (schemas)**
- The **`auth`** schema stores user accounts.
- The **`files`** schema stores file metadata and sharing tokens.

This separation lets each service operate with *only* the privileges it needs.

### **(2) Least‑privilege service roles**
Two PostgreSQL roles are created:
- **`auth_user`** — used exclusively by the Rust authentication service.
- **`file_user`** — used exclusively by the Go file service.

Each role only interacts with its own schema. This ensures that even if a service is compromised, the attacker cannot affect tables outside that domain.

---

## 2. Initialization Files

When the `database-service` container first initializes its data directory, PostgreSQL runs every ".sql" file under:
```
Database/init/
```
in lexicographic order. This makes database setup deterministic and reproducible as well as automatic.

## 3. Directory Structure

### **`01_roles.sql`** — Schemas & Roles  
This script:
- Creates the `auth` and `files` schemas.
- Creates the two service accounts (`auth_user`, `file_user`).
- Revokes public access to both schemas.
- Grants each role usage on its own schema.

Nothing in this file alters ownership of the schemas. Ownership stays with the default superuser inside the container, preventing accidental structural changes.

### **`02_schema.sql`** — Tables, FKs, Indexes, Privileges  
This script defines all important database objects:

#### **`auth.users` table**
Stores all registered users:
- `id` — UUID primary key
- `email` — unique login identifier
- `password_hash` — Argon2 hash from the Rust auth service

Indexes:
- `idx_users_email` accelerates logins.

Privileges:
- `auth_user` receives only `SELECT`, `INSERT`, `UPDATE`.

---

#### **`files.files` table**
Metadata for every uploaded file:
- `owner_id` — FK to `auth.users(id)` (cascades on delete)
- `original_name`, `stored_name`
- `size_bytes`
- Optional: `sha256`, `content_type`

Indexes:
- `idx_files_owner` — speeds up “list my files” lookups.
- `idx_files_uploaded` — helps with sorting by upload date.

#### **`files.share_tokens` table**
Supports optional public share links:
- `token` — UUID access token
- `file_id` — FK with cascade delete
- `expires_at` — optional expiration
- `one_time` — whether the link is single‑use

Privileges:
- `file_user` receives CRUD permissions only inside the `files` schema.

Default privilege statements ensure future tables inherit the same permissions.

---

## 4. Implemented Concepts 

### **Auth Service (Rust)**
- Connects as `auth_user`.
- Reads/writes only in `auth.users`.
- Verifies login attempts by comparing password hashes.
- Generates JWTs that include the user’s UUID.

### **File Service (Go)**
- Connects as `file_user`.
- Inserts file metadata into `files.files`.
- Uses the `owner_id` field (taken from the JWT `sub` claim) to isolate users.
- Creates optional sharing tokens.
- Automatically deletes file records if a user is removed.

The Go service does not store actual file contents in PostgreSQL. Files live on disk, while metadata stays in the DB.

---

## 5. Request Lifecycle

1. **User registers** → Auth service inserts into `auth.users`.
2. **User logs in** → Auth service reads their row and validates password.
3. **File upload** → File service inserts row into `files.files`.
4. **List files** → File service queries `files.files` using `owner_id`.
5. **Share file (optional)** → File service inserts into `files.share_tokens`.
6. **User deleted** → Cascades remove their files and associated share tokens.

This creates a predictable, cleanup‑safe system.

---

## 7. Extending the Schema

To modify or enhance the database:
1. Create a new numbered SQL script in `Database/init` (e.g., `03_add_logs.sql`).
2. Place tables in the correct schema.
3. Add privilege statements for the correct service role.
4. Recreate the local database (or manually apply the script) to test.

For production deployments, consider a proper migration tool rather than relying on boot‑time SQL scripts.