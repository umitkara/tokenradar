//! `digests` (schema v6, Step 18g, ADR-077): weekly summaries as they were made. The store
//! keeps the JSON it is given; [`crate::queries::WeeklySummary`] owns the format.

use rusqlite::{Connection, OptionalExtension as _, params};

use super::Result;
use crate::domain::{AccountId, Timestamp};

/// One stored summary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredDigest {
    pub window_id: i64,
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
    pub generated_at: Timestamp,
    pub version: i64,
    pub fields: String,
}

/// Stores `d` unless the window already has a summary of `period`; returns whether it did.
pub(crate) fn insert(
    conn: &Connection,
    account: AccountId,
    period: &str,
    d: &StoredDigest,
) -> Result<bool> {
    let n = conn
        .prepare_cached(
            "INSERT INTO digests
               (account_id, period, window_id, starts_at, ends_at, generated_at, version, fields)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT (window_id, period) DO NOTHING",
        )?
        .execute(params![
            account.0,
            period,
            d.window_id,
            d.starts_at.as_millis(),
            d.ends_at.as_millis(),
            d.generated_at.as_millis(),
            d.version,
            d.fields,
        ])?;
    Ok(n > 0)
}

fn row(r: &rusqlite::Row<'_>) -> rusqlite::Result<StoredDigest> {
    Ok(StoredDigest {
        window_id: r.get(0)?,
        starts_at: Timestamp::from_millis(r.get(1)?),
        ends_at: Timestamp::from_millis(r.get(2)?),
        generated_at: Timestamp::from_millis(r.get(3)?),
        version: r.get(4)?,
        fields: r.get(5)?,
    })
}

/// The summary of `period` for a window.
pub(crate) fn by_window(
    conn: &Connection,
    window_id: i64,
    period: &str,
) -> Result<Option<StoredDigest>> {
    Ok(conn
        .prepare_cached(
            "SELECT window_id, starts_at, ends_at, generated_at, version, fields FROM digests
             WHERE window_id = ?1 AND period = ?2",
        )?
        .query_row(params![window_id, period], row)
        .optional()?)
}

/// Summaries of `period` whose window ends in `(from, to]`, newest first.
pub(crate) fn ending_between(
    conn: &Connection,
    account: AccountId,
    period: &str,
    from: Timestamp,
    to: Timestamp,
) -> Result<Vec<StoredDigest>> {
    Ok(conn
        .prepare_cached(
            "SELECT window_id, starts_at, ends_at, generated_at, version, fields FROM digests
             WHERE account_id = ?1 AND period = ?2 AND ends_at > ?3 AND ends_at <= ?4
             ORDER BY ends_at DESC",
        )?
        .query_map(
            params![account.0, period, from.as_millis(), to.as_millis()],
            row,
        )?
        .collect::<rusqlite::Result<_>>()?)
}
