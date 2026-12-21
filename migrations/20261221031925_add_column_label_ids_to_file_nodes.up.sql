ALTER TABLE file_nodes ADD COLUMN label_ids uuid[] NOT NULL DEFAULT '{}';

CREATE INDEX index_file_nodes_on_label_ids ON file_nodes USING gin (label_ids);
