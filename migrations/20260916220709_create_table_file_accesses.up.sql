CREATE TABLE file_accesses (
    id uuid NOT NULL DEFAULT gen_random_uuid(),
    user_id uuid NULL,
    file_node_id uuid NOT NULL,
    token citext NOT NULL,
    can_write bool NOT NULL DEFAULT FALSE,
    expires_at timestamptz NOT NULL DEFAULT current_timestamp + interval '1 hour',
    created_at timestamptz NOT NULL DEFAULT current_timestamp,
    CONSTRAINT pkey_file_accesses PRIMARY KEY (id),
    CONSTRAINT fkey_file_accesses_to_users FOREIGN KEY (user_id) REFERENCES users(id),
    CONSTRAINT fkey_file_accesses_to_file_nodes FOREIGN KEY (file_node_id) REFERENCES file_nodes(id)
);

CREATE UNIQUE INDEX index_file_accesses_on_token ON file_accesses USING btree (token);
