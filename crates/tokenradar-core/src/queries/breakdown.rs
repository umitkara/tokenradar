//! Why a week used more or less of a limit than another (Step 18n, ADR-087): the change in
//! points split into rings with a logarithmic mean (LMDI), so the parts add up to the whole.
//!
//! ```text
//! points = messages × tokens/message × model mix × token mix × points/weighted $
//!          (volume)   (D = T/M)        (A = W·Cb/(C·T)) (B = C/Cb) (1/capacity = P/W)
//! ```
//!
//! - `C` is the API-equivalent cost, `W = Σ α_f · C_f` with the limit's weights (the capacity
//!   history's), `T` the tokens, `M` the messages (`usage_5m.events`, a proxy for work: content
//!   is never read).
//! - `Cb` is the base cost: every token at its model's input price. The token mix `C/Cb` then
//!   only moves with the token types (output, cache reads and writes); the base price belongs
//!   to the model mix together with `α`, so a move from Opus to Sonnet does not leak into it.
//! - A scoped limit counts one family without weights: its rings are capacity, `C/T` and
//!   tokens per message.
//! - `points` is the weekly peak, or for the 5-hour limit the sum of the week's window peaks.
//! - Each ring contributes `L(P₁, P₀) · ln(x₁ / x₀)`; the token mix splits further by type
//!   with `L(P₁, P₀) · ln(B₁/B₀) · Δb_t / ΔB`, which needs no logarithm of a zero share.

use std::collections::BTreeMap;

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use specta::Type;

use super::windows::window_row;
use super::zone::local_day_start;
use super::{QueryContext, Result};
use crate::calibration::scope_family;
use crate::domain::{BUCKET_MS, LimitKind, LimitRef, ModelFamily, Timestamp};
use crate::pricing::Pricing;
use crate::store::{Store, WINDOW_MATCH_TOLERANCE_MS};

/// An open week is compared once it has this many active days …
pub const EARLY_DAYS: u32 = 3;
/// … or this many points.
pub const EARLY_POINTS: f64 = 15.0;
/// Weeks the average reference holds at most.
pub const AVERAGE_WEEKS: usize = 4;
/// A family's weighted share above which the counterfactual sentence appears.
pub const COUNTERFACTUAL_SHARE: f64 = 0.10;

/// What a closed week is compared with. An open week is always compared with the same moment
/// of the week before.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum Against {
    Previous,
    Average,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum Comparison {
    Previous,
    /// The mean of up to [`AVERAGE_WEEKS`] closed weeks before.
    Average,
    /// The week before, cut at the same offset from its start.
    SameMoment,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum BreakdownStatus {
    Ready,
    /// An open week with fewer than [`EARLY_DAYS`] active days and [`EARLY_POINTS`] points.
    Early,
    /// No earlier week to compare with.
    NoReference,
    /// A side without messages or points: nothing to split.
    NoUsage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum Ring {
    /// Points per weighted dollar; shown as its inverse, the capacity.
    Capacity,
    ModelMix,
    TokenMix,
    TokensPerMessage,
    Volume,
}

/// One ring: its value on both sides and its share of the change in points.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Type)]
pub struct RingPart {
    pub ring: Ring,
    /// Capacity in USD of weighted cost per point (`W` is in micro-USD), the mixes as ratios, tokens per message, messages.
    pub before: f64,
    pub after: f64,
    /// `≈` points of the change this ring accounts for.
    pub points: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum TokenKind {
    Input,
    Output,
    CacheRead,
    CacheWrite5m,
    CacheWrite1h,
    /// Fast mode, long-context prices and web searches.
    Other,
}

/// A token type's part of the token mix ring.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Type)]
pub struct TokenPart {
    pub kind: TokenKind,
    /// Cost of this type over the base cost (over the tokens for a scoped limit).
    pub before: f64,
    pub after: f64,
    pub points: f64,
}

/// "Had `family`'s messages been Opus messages, the week would have used `points` more."
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Type)]
pub struct Counterfactual {
    pub family: ModelFamily,
    /// The family's share of the week's weighted cost, 0–1.
    pub share: f64,
    pub messages: i64,
    /// `≈` change in points; negative when Opus would have cost less.
    pub points: f64,
}

/// One side of the comparison.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Type)]
pub struct WeekSide {
    pub from: Timestamp,
    pub to: Timestamp,
    /// Weeks averaged (1 unless the reference is the average).
    pub weeks: u32,
    pub points: f64,
    pub messages: f64,
    /// Five-minute slices with use (ADR-081), in milliseconds.
    pub active_ms: f64,
    pub subagent_messages: f64,
    /// A window behind `points` is estimated.
    pub estimated: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct WeekBreakdown {
    pub window_id: i64,
    pub limit: LimitRef,
    pub compared: Comparison,
    pub status: BreakdownStatus,
    pub subject: Option<WeekSide>,
    pub reference: Option<WeekSide>,
    /// Points after minus before.
    pub change: Option<f64>,
    /// Capacity, model mix (not for a scoped limit), token mix, tokens per message, volume.
    pub rings: Vec<RingPart>,
    pub tokens: Vec<TokenPart>,
    /// Both sides rest on measured windows. Otherwise the capacity ring holds what the
    /// estimate cannot tell apart and is shown without a number.
    pub capacity_measured: bool,
    pub counterfactual: Option<Counterfactual>,
    pub generated_at: Timestamp,
}

/// Sums of one side.
#[derive(Debug, Clone, Default)]
struct Agg {
    messages: f64,
    subagent: f64,
    tokens: f64,
    cost: f64,
    base: f64,
    weighted: f64,
    /// Indexed like [`KINDS`].
    typed: [f64; 6],
    /// Weighted cost and messages per family.
    families: BTreeMap<ModelFamily, (f64, f64)>,
    active: f64,
    days: u32,
    points: f64,
    estimated: bool,
}

const KINDS: [TokenKind; 6] = [
    TokenKind::Input,
    TokenKind::Output,
    TokenKind::CacheRead,
    TokenKind::CacheWrite5m,
    TokenKind::CacheWrite1h,
    TokenKind::Other,
];

impl Agg {
    fn scale(mut self, n: f64) -> Self {
        for v in [
            &mut self.messages,
            &mut self.subagent,
            &mut self.tokens,
            &mut self.cost,
            &mut self.base,
            &mut self.weighted,
            &mut self.active,
            &mut self.points,
        ] {
            *v /= n;
        }
        for t in &mut self.typed {
            *t /= n;
        }
        for v in self.families.values_mut() {
            v.0 /= n;
            v.1 /= n;
        }
        self
    }

    fn add(&mut self, o: &Self) {
        self.messages += o.messages;
        self.subagent += o.subagent;
        self.tokens += o.tokens;
        self.cost += o.cost;
        self.base += o.base;
        self.weighted += o.weighted;
        self.active += o.active;
        self.points += o.points;
        self.days = self.days.max(o.days);
        self.estimated |= o.estimated;
        for (a, b) in self.typed.iter_mut().zip(o.typed) {
            *a += b;
        }
        for (f, v) in &o.families {
            let e = self.families.entry(*f).or_default();
            e.0 += v.0;
            e.1 += v.1;
        }
    }

    fn side(&self, from: i64, to: i64, weeks: u32) -> WeekSide {
        WeekSide {
            from: Timestamp::from_millis(from),
            to: Timestamp::from_millis(to),
            weeks,
            points: self.points,
            messages: self.messages,
            active_ms: self.active,
            subagent_messages: self.subagent,
            estimated: self.estimated,
        }
    }

    /// Ring values: `(ring, value)`; `scoped` drops the model mix and folds the base price
    /// into the token mix.
    fn factors(&self, scoped: bool) -> Vec<(Ring, f64)> {
        let mut out = vec![(Ring::Capacity, self.points / self.weighted)];
        if scoped {
            out.push((Ring::TokenMix, self.cost / self.tokens));
        } else {
            out.push((
                Ring::ModelMix,
                self.weighted * self.base / (self.cost * self.tokens),
            ));
            out.push((Ring::TokenMix, self.cost / self.base));
        }
        out.push((Ring::TokensPerMessage, self.tokens / self.messages));
        out.push((Ring::Volume, self.messages));
        out
    }

    /// The token mix's terms, summing to its value.
    fn type_shares(&self, scoped: bool) -> [f64; 6] {
        let div = if scoped { self.tokens } else { self.base };
        self.typed.map(|t| t / div)
    }

    fn usable(&self) -> bool {
        self.messages > 0.0
            && self.tokens > 0.0
            && self.cost > 0.0
            && self.base > 0.0
            && self.weighted > 0.0
            && self.points > 0.0
    }
}

/// Logarithmic mean; `L(x, x) = x`, `L(x, 0) = 0`.
fn log_mean(a: f64, b: f64) -> f64 {
    if a <= 0.0 || b <= 0.0 {
        0.0
    } else if (a - b).abs() <= 1e-12 * a.max(b) {
        a
    } else {
        (a - b) / (a.ln() - b.ln())
    }
}

/// The breakdown of weekly window `window_id` against `against` for `limit`.
pub fn week_breakdown(
    store: &Store,
    ctx: &QueryContext<'_>,
    window_id: i64,
    against: Against,
    limit: &LimitRef,
) -> Result<WeekBreakdown> {
    let now = ctx.now.as_millis();
    let (weights, _) = super::capacity::weights(ctx, limit);
    let family = scope_family(limit.scope.as_ref());
    let scoped = limit.kind == LimitKind::WeeklyScoped;
    let empty = |compared, status| WeekBreakdown {
        window_id,
        limit: limit.clone(),
        compared,
        status,
        subject: None,
        reference: None,
        change: None,
        rings: Vec::new(),
        tokens: Vec::new(),
        capacity_measured: false,
        counterfactual: None,
        generated_at: ctx.now,
    };
    let weeks: Vec<(i64, i64, i64)> = store.read(|c| weekly_windows(c, ctx, window_id))?;
    let Some(&(_, starts, resets)) = weeks.first() else {
        return Ok(empty(Comparison::Previous, BreakdownStatus::NoReference));
    };
    let open = resets > now;
    let compared = match (open, against) {
        (true, _) => Comparison::SameMoment,
        (false, Against::Previous) => Comparison::Previous,
        (false, Against::Average) => Comparison::Average,
    };
    let refs: Vec<(i64, i64, i64)> = match compared {
        Comparison::Average => weeks[1..].iter().take(AVERAGE_WEEKS).copied().collect(),
        _ => weeks[1..].iter().take(1).copied().collect(),
    };
    let cut = |s: i64, r: i64| if open { (s + (now - starts)).min(r) } else { r };
    let side = |c: &Connection, id: i64, s: i64, r: i64| -> Result<Agg> {
        let to = cut(s, r);
        let mut agg = usage(c, ctx, s, to, &weights, family)?;
        let (points, estimated) = points(c, ctx, limit, id, s, r, to, open)?;
        agg.points = points;
        agg.estimated = estimated;
        Ok(agg)
    };
    let (subject, reference) = store.read(|c| {
        let subject = side(c, window_id, starts, resets)?;
        let mut reference: Option<Agg> = None;
        for &(id, s, r) in &refs {
            let a = side(c, id, s, r)?;
            reference.get_or_insert_with(Agg::default).add(&a);
        }
        Ok((subject, reference))
    })?;
    let to = cut(starts, resets);
    if open && subject.days < EARLY_DAYS && subject.points < EARLY_POINTS {
        return Ok(WeekBreakdown {
            subject: Some(subject.side(starts, to, 1)),
            ..empty(compared, BreakdownStatus::Early)
        });
    }
    let Some(reference) = reference else {
        return Ok(WeekBreakdown {
            subject: Some(subject.side(starts, to, 1)),
            ..empty(compared, BreakdownStatus::NoReference)
        });
    };
    let n = u32::try_from(refs.len()).unwrap_or(1);
    let reference = reference.scale(f64::from(n));
    let (ref_from, ref_to) = {
        let oldest = refs.last().expect("a reference has weeks");
        (oldest.1, cut(refs[0].1, refs[0].2))
    };
    let base = WeekBreakdown {
        subject: Some(subject.side(starts, to, 1)),
        reference: Some(reference.side(ref_from, ref_to, n)),
        change: Some(subject.points - reference.points),
        capacity_measured: !subject.estimated && !reference.estimated,
        counterfactual: if scoped {
            None
        } else {
            counterfactual(&subject)
        },
        ..empty(compared, BreakdownStatus::Ready)
    };
    if !subject.usable() || !reference.usable() {
        return Ok(WeekBreakdown {
            status: BreakdownStatus::NoUsage,
            ..base
        });
    }
    let (rings, tokens) = split(&subject, &reference, scoped);
    Ok(WeekBreakdown {
        rings,
        tokens,
        ..base
    })
}

/// The rings and the token mix's parts (see the module docs).
fn split(subject: &Agg, reference: &Agg, scoped: bool) -> (Vec<RingPart>, Vec<TokenPart>) {
    let w = log_mean(subject.points, reference.points);
    let rings: Vec<RingPart> = subject
        .factors(scoped)
        .into_iter()
        .zip(reference.factors(scoped))
        .map(|((ring, after), (_, before))| RingPart {
            ring,
            before: if ring == Ring::Capacity {
                1e-6 / before
            } else {
                before
            },
            after: if ring == Ring::Capacity {
                1e-6 / after
            } else {
                after
            },
            points: w * (after / before).ln(),
        })
        .collect();
    let mix = rings
        .iter()
        .find(|r| r.ring == Ring::TokenMix)
        .map_or(0.0, |r| r.points);
    let (b1, b0) = (subject.type_shares(scoped), reference.type_shares(scoped));
    let (s1, s0): (f64, f64) = (b1.iter().sum(), b0.iter().sum());
    let tokens: Vec<TokenPart> = KINDS
        .iter()
        .enumerate()
        .map(|(i, &kind)| TokenPart {
            kind,
            before: b0[i],
            after: b1[i],
            points: if (s1 - s0).abs() > 1e-12 {
                mix * (b1[i] - b0[i]) / (s1 - s0)
            } else {
                0.0
            },
        })
        .collect();
    (rings, tokens)
}

/// The weekly window `id` and the closed weekly windows before it, newest first:
/// `(id, starts_at, resets_at)`.
fn weekly_windows(c: &Connection, ctx: &QueryContext<'_>, id: i64) -> Result<Vec<(i64, i64, i64)>> {
    let Some((starts, resets)) = c
        .prepare_cached(
            "SELECT starts_at, resets_at FROM limit_windows
             WHERE id = ?1 AND account_id = ?2 AND limit_kind = 'weekly_all' AND scope IS NULL",
        )?
        .query_row(params![id, ctx.account.0], |r| Ok((r.get(0)?, r.get(1)?)))
        .optional()?
    else {
        return Ok(Vec::new());
    };
    let mut out = vec![(id, starts, resets)];
    out.extend(
        c.prepare_cached(
            "SELECT id, starts_at, resets_at FROM limit_windows
             WHERE account_id = ?1 AND limit_kind = 'weekly_all' AND scope IS NULL
               AND resets_at <= ?2
             ORDER BY resets_at DESC LIMIT ?3",
        )?
        .query_map(
            params![
                ctx.account.0,
                starts + WINDOW_MATCH_TOLERANCE_MS,
                i64::try_from(AVERAGE_WEEKS).unwrap_or(4)
            ],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?
        .into_iter()
        .filter(|w| w.0 != id),
    );
    Ok(out)
}

/// Usage sums of `[from, to)`, only `family` for a scoped limit.
fn usage(
    c: &Connection,
    ctx: &QueryContext<'_>,
    from: i64,
    to: i64,
    weights: &BTreeMap<ModelFamily, f64>,
    family: Option<ModelFamily>,
) -> Result<Agg> {
    type Row = (String, String, String, [i64; 7]);
    let rows: Vec<Row> = c
        .prepare_cached(
            "SELECT m.name, m.family, s.kind, SUM(u.events), SUM(u.input), SUM(u.output),
                    SUM(u.cache_read), SUM(u.cache_w5m), SUM(u.cache_w1h), SUM(u.cost_micro_usd)
             FROM usage_5m u JOIN models m ON m.id = u.model_id
             JOIN sessions s ON s.id = u.session_id
             WHERE u.account_id = ?1 AND u.bucket_ts >= ?2 AND u.bucket_ts < ?3
             GROUP BY u.model_id, s.kind",
        )?
        .query_map(params![ctx.account.0, from, to], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                [
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                    r.get(6)?,
                    r.get(7)?,
                    r.get(8)?,
                    r.get(9)?,
                ],
            ))
        })?
        .collect::<rusqlite::Result<_>>()?;
    let pricing = Pricing::claude();
    let mut agg = Agg::default();
    #[allow(clippy::cast_precision_loss)]
    let f = |v: i64| v as f64;
    for (name, fam, kind, [events, input, output, read, w5, w1, cost]) in rows {
        let fam = fam.parse::<ModelFamily>().unwrap_or(ModelFamily::Unknown);
        if fam == ModelFamily::Synthetic || family.is_some_and(|x| x != fam) {
            continue;
        }
        let (price, _) = pricing.lookup(&name);
        let p = price.input;
        let typed = [
            p * f(input),
            price.output * f(output),
            p * price.cache_read_mult * f(read),
            p * price.cache_write_5m_mult * f(w5),
            p * price.cache_write_1h_mult * f(w1),
        ];
        let tokens = f(input + output + read + w5 + w1);
        let weighted = f(cost) * weights.get(&fam).copied().unwrap_or(1.0);
        agg.messages += f(events);
        if kind == "subagent" {
            agg.subagent += f(events);
        }
        agg.tokens += tokens;
        agg.cost += f(cost);
        agg.base += p * tokens;
        agg.weighted += weighted;
        for (a, t) in agg.typed.iter_mut().zip(typed) {
            *a += t;
        }
        agg.typed[5] += f(cost) - typed.iter().sum::<f64>();
        let e = agg.families.entry(fam).or_default();
        e.0 += weighted;
        e.1 += f(events);
    }
    let buckets: Vec<i64> = c
        .prepare_cached(
            "SELECT DISTINCT u.bucket_ts FROM usage_5m u
             WHERE u.account_id = ?1 AND u.bucket_ts >= ?2 AND u.bucket_ts < ?3",
        )?
        .query_map(params![ctx.account.0, from, to], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    #[allow(clippy::cast_precision_loss)]
    {
        agg.active = buckets.len() as f64 * BUCKET_MS as f64;
    }
    let mut days: Vec<i64> = buckets
        .iter()
        .map(|b| local_day_start(ctx.zone, Timestamp::from_millis(*b)).as_millis())
        .collect();
    days.sort_unstable();
    days.dedup();
    agg.days = u32::try_from(days.len()).unwrap_or(u32::MAX);
    Ok(agg)
}

/// Points of `limit` in the week `[starts, resets)` cut at `to`, and whether an estimated
/// window is behind them.
#[allow(clippy::too_many_arguments)]
fn points(
    c: &Connection,
    ctx: &QueryContext<'_>,
    limit: &LimitRef,
    weekly_id: i64,
    starts: i64,
    resets: i64,
    to: i64,
    cut: bool,
) -> Result<(f64, bool)> {
    let ids: Vec<i64> = match limit.kind {
        LimitKind::WeeklyAll => vec![weekly_id],
        LimitKind::WeeklyScoped => c
            .prepare_cached(
                "SELECT id FROM limit_windows
                 WHERE account_id = ?1 AND limit_kind = 'weekly_scoped' AND scope IS ?2
                   AND resets_at BETWEEN ?3 - ?4 AND ?3 + ?4",
            )?
            .query_map(
                params![
                    ctx.account.0,
                    limit.scope.as_ref().map(ToString::to_string),
                    resets,
                    WINDOW_MATCH_TOLERANCE_MS
                ],
                |r| r.get(0),
            )?
            .collect::<rusqlite::Result<_>>()?,
        // A cut week counts only the 5-hour windows that closed before the cut, on both sides.
        _ => c
            .prepare_cached(
                "SELECT id FROM limit_windows
                 WHERE account_id = ?1 AND limit_kind = 'session' AND scope IS NULL
                   AND resets_at > ?2 AND resets_at <= ?3",
            )?
            .query_map(
                params![ctx.account.0, starts, if cut { to } else { resets }],
                |r| r.get(0),
            )?
            .collect::<rusqlite::Result<_>>()?,
    };
    let (mut total, mut estimated) = (0.0, false);
    for id in ids {
        let Some(row) = window_row(c, ctx, id)? else {
            continue;
        };
        estimated |= row.estimated;
        let peak = row.peak_percent.unwrap_or(0.0);
        let value = if cut && limit.kind != LimitKind::Session && to < resets {
            if row.estimated {
                // An estimated week grows with its cost: scale the estimate to the cut.
                let all = row.cost.0.max(1);
                let part: i64 = c
                    .prepare_cached(
                        "SELECT COALESCE(SUM(cost_micro_usd), 0) FROM usage_5m
                         WHERE account_id = ?1 AND bucket_ts >= ?2 AND bucket_ts < ?3",
                    )?
                    .query_row(params![ctx.account.0, starts, to], |r| r.get(0))?;
                #[allow(clippy::cast_precision_loss)]
                let share = (part as f64 / all as f64).min(1.0);
                peak * share
            } else {
                max_reading(c, ctx, limit, row.resets_at.as_millis(), to)?
            }
        } else {
            peak
        };
        total += value;
    }
    Ok((total, estimated))
}

/// The highest reading of the window resetting at `resets` before `to`.
fn max_reading(
    c: &Connection,
    ctx: &QueryContext<'_>,
    limit: &LimitRef,
    resets: i64,
    to: i64,
) -> Result<f64> {
    Ok(c.prepare_cached(
        "SELECT COALESCE(MAX(percent), 0) FROM limit_snapshots
         WHERE account_id = ?1 AND limit_kind = ?2 AND scope IS ?3
           AND observed_at >= ?4 AND observed_at < ?5
           AND resets_at BETWEEN ?6 - ?7 AND ?6 + ?7 AND source IN ('statusline', 'api')",
    )?
    .query_row(
        params![
            ctx.account.0,
            limit.kind.as_str(),
            limit.scope.as_ref().map(ToString::to_string),
            resets - 8 * 86_400_000,
            to,
            resets,
            WINDOW_MATCH_TOLERANCE_MS
        ],
        |r| r.get(0),
    )?)
}

/// The largest non-Opus family above [`COUNTERFACTUAL_SHARE`] of the weighted cost, priced as
/// the week's average Opus message.
fn counterfactual(a: &Agg) -> Option<Counterfactual> {
    let (opus_w, opus_m) = a.families.get(&ModelFamily::Opus).copied()?;
    if opus_m <= 0.0 || a.weighted <= 0.0 || a.points <= 0.0 {
        return None;
    }
    let (family, (w, m)) = a
        .families
        .iter()
        .filter(|(f, _)| **f != ModelFamily::Opus)
        .max_by(|x, y| x.1.0.total_cmp(&y.1.0))?;
    let share = w / a.weighted;
    if share <= COUNTERFACTUAL_SHARE {
        return None;
    }
    let replaced = a.weighted - w + m * opus_w / opus_m;
    #[allow(clippy::cast_possible_truncation)]
    Some(Counterfactual {
        family: *family,
        share,
        messages: m.round() as i64,
        points: a.points * (replaced / a.weighted - 1.0),
    })
}
