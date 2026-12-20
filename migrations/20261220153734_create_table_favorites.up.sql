CREATE TABLE favorites (
    id uuid NOT NULL DEFAULT gen_random_uuid(),
    user_id uuid NOT NULL,
    file_node_id uuid NOT NULL,
    created_at timestamptz NOT NULL DEFAULT current_timestamp,
    CONSTRAINT pkey_favorites PRIMARY KEY (id),
    CONSTRAINT fkey_favorites_to_users FOREIGN KEY (user_id) REFERENCES users(id),
    CONSTRAINT fkey_favorites_to_file_nodes FOREIGN KEY (file_node_id) REFERENCES file_nodes(id)
);

CREATE UNIQUE INDEX index_favorites_on_user_id_file_node_id ON favorites USING btree (user_id, file_node_id);
