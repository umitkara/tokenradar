-- Step 18g (ADR-077): weekly summaries as they were made, so a week's summary reads later the
-- way it read when the week closed. Fields, not text: the text is written when it is shown, in
-- the language of that moment. Rows are never deleted (about 52 a year).
CREATE TABLE digests (
  id INTEGER PRIMARY KEY,
  account_id INTEGER NOT NULL REFERENCES accounts (id),
  period TEXT NOT NULL,                                     -- 'weekly'
  window_id INTEGER NOT NULL REFERENCES limit_windows (id) ON DELETE CASCADE,
  starts_at INTEGER NOT NULL,
  ends_at INTEGER NOT NULL,                                 -- the window's reset
  generated_at INTEGER NOT NULL,
  version INTEGER NOT NULL,                                 -- of `fields`
  fields TEXT NOT NULL,                                     -- JSON
  UNIQUE (window_id, period));
CREATE INDEX ix_digests_acct_end ON digests (account_id, period, ends_at);
