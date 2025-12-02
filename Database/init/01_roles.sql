-- Schemas, used to separate the users and their files
CREATE SCHEMA IF NOT EXISTS auth;
CREATE SCHEMA IF NOT EXISTS files;

-- Service roles (login users, used for docker containers, etc)
-- This block is idempotent, it will not recreate roles if they already exist and will not change passwords
DO $$
BEGIN
  IF NOT EXISTS (SELECT FROM pg_roles WHERE rolname = 'auth_user') THEN
    CREATE ROLE auth_user LOGIN PASSWORD 'change_this_auth';
  END IF;
  IF NOT EXISTS (SELECT FROM pg_roles WHERE rolname = 'file_user') THEN
    CREATE ROLE file_user LOGIN PASSWORD 'change_this_file';
  END IF;
END$$;

-- Database ownership and privileges, used for docker containers
-- Default privileges: 
REVOKE ALL ON SCHEMA auth  FROM PUBLIC;
REVOKE ALL ON SCHEMA files FROM PUBLIC;

-- Ownership stays with the superuser;
GRANT USAGE ON SCHEMA auth  TO auth_user;
GRANT USAGE ON SCHEMA files TO file_user;
