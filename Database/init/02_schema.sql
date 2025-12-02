-- AUTH SCHEMA
CREATE TABLE IF NOT EXISTS auth.users (
  id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  email        TEXT NOT NULL UNIQUE,
  password_hash TEXT NOT NULL,
  created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Index for quick lookup by email
CREATE INDEX IF NOT EXISTS idx_users_email ON auth.users (email);

-- Least-privilege for auth service
GRANT SELECT, INSERT, UPDATE ON auth.users TO auth_user;
GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA auth TO auth_user;

-- default privileges for new tables/sequences in auth schema
ALTER DEFAULT PRIVILEGES IN SCHEMA auth
  GRANT SELECT, INSERT, UPDATE ON TABLES TO auth_user;
ALTER DEFAULT PRIVILEGES IN SCHEMA auth
  GRANT USAGE, SELECT ON SEQUENCES TO auth_user;

-- FILES SCHEMA
CREATE TABLE IF NOT EXISTS files.files (
  id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  owner_id      UUID NOT NULL,               -- references auth.users(id) logically
  original_name TEXT NOT NULL,
  stored_name   TEXT NOT NULL,              -- e.g., UUID + extension
  size_bytes    BIGINT NOT NULL,
  content_type  TEXT,
  sha256        TEXT,                       -- optional integrity field
  uploaded_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- creating foreign key constraint to link files to their owners
ALTER TABLE files.files
  ADD CONSTRAINT fk_owner
  FOREIGN KEY (owner_id) REFERENCES auth.users(id) ON DELETE CASCADE;

-- Indexes for performance
CREATE INDEX IF NOT EXISTS idx_files_owner    ON files.files (owner_id);
CREATE INDEX IF NOT EXISTS idx_files_uploaded ON files.files (uploaded_at DESC);

-- Public sharing
CREATE TABLE IF NOT EXISTS files.share_tokens (
  token       UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  file_id     UUID NOT NULL,
  created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
  expires_at  TIMESTAMPTZ,                 -- NULL = no expiry / or set policy
  one_time    BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS idx_share_tokens_file ON files.share_tokens(file_id);

-- Adding foreign key constraint to link share tokens to files
ALTER TABLE files.share_tokens
  ADD CONSTRAINT fk_file
  FOREIGN KEY (file_id) REFERENCES files.files(id) ON DELETE CASCADE;

-- Least-privilege for file service
GRANT SELECT, INSERT, UPDATE, DELETE ON files.files        TO file_user;
GRANT SELECT, INSERT, UPDATE, DELETE ON files.share_tokens TO file_user;
GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA files TO file_user;

-- default privileges for new tables/sequences in files schema
ALTER DEFAULT PRIVILEGES IN SCHEMA files
  GRANT SELECT, INSERT, UPDATE, DELETE ON TABLES TO file_user;
ALTER DEFAULT PRIVILEGES IN SCHEMA files
  GRANT USAGE, SELECT ON SEQUENCES TO file_user;
