-- ADR-089: a session belongs to the folder it started in, the one its `projects/<dir>` name
-- encodes, not to a subfolder it recorded first. Read every live file again from the start so
-- the indexer files the affected sessions under that folder. Projects left without sessions
-- stay in the table; every list starts from usage and never shows them.
UPDATE source_files SET offset = 0, size = 0, mtime = 0 WHERE deleted_at IS NULL;
