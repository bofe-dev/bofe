CREATE TABLE usage_billings (
    id uuid NOT NULL DEFAULT gen_random_uuid(),
    user_id uuid NOT NULL,
    size_bytes bigint NOT NULL,
    started_at timestamptz NOT NULL,
    finished_at timestamptz NULL,
    notified_at timestamptz NULL,
    created_at timestamptz NOT NULL DEFAULT current_timestamp,
    updated_at timestamptz NULL,
    CONSTRAINT pkey_usage_billings PRIMARY KEY (id),
    CONSTRAINT fkey_usage_billings_to_users FOREIGN KEY (user_id) REFERENCES users(id)
);

SELECT manage_updated_at('usage_billings');
