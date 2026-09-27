CREATE TABLE applications (
    id uuid NOT NULL DEFAULT gen_random_uuid(),
    name citext NOT NULL,
    jwe_secret bytea NOT NULL,
    jwt_secret bytea NOT NULL,
    deprecated_at timestamptz NULL,
    created_at timestamptz NOT NULL DEFAULT current_timestamp,
    updated_at timestamptz NULL,
    CONSTRAINT pkey_applications PRIMARY KEY (id)
);

CREATE UNIQUE INDEX index_applications_on_name ON applications USING btree (name);
CREATE UNIQUE INDEX index_applications_on_jwe_secret ON applications USING btree (jwe_secret);
CREATE UNIQUE INDEX index_applications_on_jwt_secret ON applications USING btree (jwt_secret);

SELECT manage_updated_at('applications');
