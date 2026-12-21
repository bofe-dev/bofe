CREATE DOMAIN color_code AS varchar(7) CHECK (value ~ '^#[[:xdigit:]]{3,6}$');

CREATE TABLE labels (
    id uuid NOT NULL DEFAULT gen_random_uuid(),
    user_id uuid NOT NULL,
    name citext NOT NULL,
    color_code color_code NOT NULL DEFAULT '#999',
    search tsvector GENERATED ALWAYS AS (to_tsvector('english', name)) STORED,
    created_at timestamptz NOT NULL DEFAULT current_timestamp,
    updated_at timestamptz NULL,
    CONSTRAINT pkey_labels PRIMARY KEY (id),
    CONSTRAINT fkey_labels_to_users FOREIGN KEY (user_id) REFERENCES users(id)
);

CREATE UNIQUE INDEX index_labels_on_user_id_name ON labels USING btree (user_id, name);
CREATE INDEX index_labels_on_search ON labels USING gin (search);

SELECT manage_updated_at('labels');
