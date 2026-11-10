CREATE TYPE file_node_visibility AS ENUM ('private', 'users', 'public');

CREATE TABLE file_nodes (
    id uuid NOT NULL DEFAULT gen_random_uuid(),
    user_id uuid NOT NULL,
    parent_id uuid NULL DEFAULT NULL,
    blob_id uuid NULL DEFAULT NULL,
    name citext NOT NULL,
    visibility file_node_visibility NOT NULL DEFAULT 'private',
    is_file boolean NOT NULL GENERATED ALWAYS AS (blob_id IS NOT NULL) STORED,
    is_folder boolean NOT NULL GENERATED ALWAYS AS (blob_id IS NULL) STORED,
    trashed_at timestamptz NULL DEFAULT NULL,
    created_at timestamptz NOT NULL DEFAULT current_timestamp,
    updated_at timestamptz NULL,
    CONSTRAINT pkey_file_nodes PRIMARY KEY (id),
    CONSTRAINT fkey_file_nodes_to_users FOREIGN KEY (user_id) REFERENCES users(id),
    CONSTRAINT fkey_file_nodes_to_parent_nodes FOREIGN KEY (parent_id) REFERENCES file_nodes(id),
    CONSTRAINT fkey_file_nodes_to_blobs FOREIGN KEY (blob_id) REFERENCES blobs(id)
);

CREATE UNIQUE INDEX index_file_nodes_on_user_id_parent_id_name ON file_nodes (
    user_id, parent_id, name
) NULLS NOT DISTINCT WHERE trashed_at IS NULL;

SELECT manage_updated_at('file_nodes');
