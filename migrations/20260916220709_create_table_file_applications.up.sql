CREATE TABLE file_applications (
    id uuid NOT NULL DEFAULT gen_random_uuid(),
    name citext NOT NULL,
    url varchar(255) NOT NULL,
    accepted_files jsonb NOT NULL,
    can_create bool NOT NULL DEFAULT FALSE,
    can_update bool NOT NULL DEFAULT FALSE,
    jwe_secret bytea NOT NULL,
    jwt_secret bytea NOT NULL,
    deprecated_at timestamptz NULL,
    created_at timestamptz NOT NULL DEFAULT current_timestamp,
    updated_at timestamptz NULL,
    CONSTRAINT pkey_file_applications PRIMARY KEY (id)
);

CREATE UNIQUE INDEX index_file_applications_on_name ON file_applications USING btree (name);
CREATE UNIQUE INDEX index_file_applications_on_jwe_secret ON file_applications USING btree (jwe_secret);
CREATE UNIQUE INDEX index_file_applications_on_jwt_secret ON file_applications USING btree (jwt_secret);

SELECT manage_updated_at('file_applications');
