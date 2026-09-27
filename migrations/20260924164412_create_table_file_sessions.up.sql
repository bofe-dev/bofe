CREATE TABLE file_sessions (
    id uuid NOT NULL DEFAULT gen_random_uuid(),
    file_application_id uuid NOT NULL,
    session_id uuid NOT NULL,
    file_node_id uuid NOT NULL,
    token citext NOT NULL,
    ip_address varchar(255) NOT NULL,
    expires_at timestamptz NOT NULL DEFAULT current_timestamp + interval '1 day',
    created_at timestamptz NOT NULL DEFAULT current_timestamp,
    updated_at timestamptz NULL,
    CONSTRAINT pkey_file_sessions PRIMARY KEY (id),
    CONSTRAINT fkey_file_sessions_to_file_applications
        FOREIGN KEY (file_application_id) REFERENCES file_applications(id),
    CONSTRAINT fkey_file_sessions_to_sessions FOREIGN KEY (session_id) REFERENCES sessions(id),
    CONSTRAINT fkey_file_sessions_to_file_nodes FOREIGN KEY (file_node_id) REFERENCES file_nodes(id)
);

CREATE UNIQUE INDEX index_file_sessions_on_token ON file_sessions USING btree (token);

SELECT manage_updated_at('file_sessions');
