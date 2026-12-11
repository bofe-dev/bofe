ALTER TYPE blob_file_type ADD VALUE IF 'image/apng' BEFORE 'image/gif';
ALTER TYPE blob_file_type ADD VALUE IF 'image/avif' BEFORE 'image/gif';
ALTER TYPE blob_file_type ADD VALUE IF 'image/bmp' BEFORE 'image/gif';
ALTER TYPE blob_file_type ADD VALUE IF 'image/vnd.microsoft.icon' BEFORE 'image/webp';
