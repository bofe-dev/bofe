ALTER TABLE file_nodes ADD COLUMN search tsvector GENERATED ALWAYS AS (to_tsvector('english', name)) STORED;

CREATE INDEX index_file_nodes_on_search ON file_nodes USING gin (search);
