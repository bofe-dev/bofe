CREATE TABLE billable_space_usages (
    id uuid NOT NULL DEFAULT gen_random_uuid(),
    user_id uuid NOT NULL,
    size_bytes bigint NOT NULL,
    started_at timestamptz NOT NULL,
    finished_at timestamptz NULL,
    created_at timestamptz NOT NULL DEFAULT current_timestamp,
    updated_at timestamptz NULL,
    CONSTRAINT pkey_billable_space_usages PRIMARY KEY (id),
    CONSTRAINT fkey_billable_space_usages_to_users FOREIGN KEY (user_id) REFERENCES users(id)
);

SELECT manage_updated_at('billable_space_usages');
