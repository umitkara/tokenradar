//! Plan history of an account (Step 18n, ADR-087): when `.credentials.json` showed a new
//! `subscriptionType` or `rateLimitTier`. Capacity comparisons never cross a plan change.
//!
//! Kept as JSON in `kv` under `plan_history:<account>`: a handful of rows that only the
//! capacity history reads. Changes before the first recorded row are unknown.

use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use super::{Result, kv};
use crate::domain::{AccountId, Timestamp};

/// From `since` on, the account had this plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanMark {
    pub since: Timestamp,
    pub plan: Option<String>,
    pub tier: Option<String>,
}

fn key(account: AccountId) -> String {
    format!("plan_history:{}", account.0)
}

pub(crate) fn history(conn: &Connection, account: AccountId) -> Result<Vec<PlanMark>> {
    Ok(kv::get(conn, &key(account))?
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default())
}

/// Appends a mark when the plan differs from the newest one; returns whether it did. A read
/// without any plan field says nothing and is skipped.
pub(crate) fn record(
    conn: &Connection,
    account: AccountId,
    plan: Option<&str>,
    tier: Option<&str>,
    at: Timestamp,
) -> Result<bool> {
    if plan.is_none() && tier.is_none() {
        return Ok(false);
    }
    let mut marks = history(conn, account)?;
    let same = marks
        .last()
        .is_some_and(|m| m.plan.as_deref() == plan && m.tier.as_deref() == tier);
    if same {
        return Ok(false);
    }
    marks.push(PlanMark {
        since: at,
        plan: plan.map(str::to_owned),
        tier: tier.map(str::to_owned),
    });
    let json = serde_json::to_string(&marks).expect("plan marks serialize");
    kv::set(conn, &key(account), &json)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::testutil::{memory_db, seed};

    #[test]
    fn only_changes_are_recorded() {
        let conn = memory_db();
        let f = seed(&conn);
        let t = Timestamp::from_millis;
        assert!(record(&conn, f.account, Some("max"), Some("max_5x"), t(1)).expect("store"));
        assert!(!record(&conn, f.account, Some("max"), Some("max_5x"), t(2)).expect("store"));
        assert!(!record(&conn, f.account, None, None, t(3)).expect("store"));
        assert!(record(&conn, f.account, Some("max"), Some("max_20x"), t(4)).expect("store"));
        let h = history(&conn, f.account).expect("store");
        assert_eq!(h.len(), 2);
        assert_eq!(h[1].since, t(4));
        assert_eq!(h[1].tier.as_deref(), Some("max_20x"));
    }
}
