-- Step 18k (ADR-081): usage events per session tree (a main session with its subagents) and
-- 5-minute bucket, kept in step with `usage_5m`. Active time is the number of a tree's buckets;
-- counting them from `usage_5m` needs a join per row and made the session list five times
-- slower. Never pruned, like `usage_5m`.
CREATE TABLE tree_buckets (
  account_id INTEGER NOT NULL REFERENCES accounts (id),
  root_id    INTEGER NOT NULL REFERENCES sessions (id),
  bucket_ts  INTEGER NOT NULL,
  events     INTEGER NOT NULL,
  PRIMARY KEY (account_id, root_id, bucket_ts)
) WITHOUT ROWID;

INSERT INTO tree_buckets (account_id, root_id, bucket_ts, events)
SELECT u.account_id, COALESCE(s.root_id, s.id), u.bucket_ts, SUM(u.events)
FROM usage_5m u JOIN sessions s ON s.id = u.session_id
GROUP BY 1, 2, 3
HAVING SUM(u.events) > 0;
