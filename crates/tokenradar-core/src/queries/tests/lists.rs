//! Step 18h: list totals, ascending sorts, branch search, the ranged project detail, running
//! projects, the project picker and the project export.

use super::*;
use crate::export::{ExportFormat, ExportOptions, ExportRequest, export};
use tokenradar_i18n::Locale;

impl Env {
    /// Sets what the indexer would have recorded for a session.
    fn meta(&self, id: SessionId, first: i64, last: i64, branch: Option<&str>) {
        let branch = branch.map(str::to_owned);
        self.store
            .writer()
            .call(move |c| {
                c.execute(
                    "UPDATE sessions SET first_ts = ?2, last_ts = ?3, git_branch = ?4
                     WHERE id = ?1",
                    rusqlite::params![id.0, first, last, branch],
                )?;
                Ok(())
            })
            .expect("meta");
    }
}

fn ids(page: &SessionPage) -> Vec<SessionId> {
    page.items.iter().map(|s| s.id).collect()
}

fn asc(by: SessionSort) -> SessionOrder {
    SessionOrder {
        by,
        dir: SortDir::Asc,
    }
}

#[test]
fn session_totals_match_the_whole_list() {
    let e = Env::new();
    let (main, _, second, third) = week_fixture(&e);
    e.meta(main, T0 + HOUR, T0 + 3 * HOUR, Some("feature/parser"));
    let cals = [cal(0.5, 0.9, 3)];
    let zone = FixedZone::utc();
    let ctx = e.ctx(&cals, &zone, T0 + 4 * DAY);
    let live = ["cccccccc-3333".to_owned()];
    let check = |f: SessionFilter| {
        let totals = session_totals(&e.store, &ctx, &f, &live).expect("totals");
        let rows = list_sessions(&e.store, &ctx, &f, SessionSort::Cost, None, None, &live)
            .expect("list")
            .items;
        assert_eq!(totals.sessions as usize, rows.len(), "{f:?}");
        assert_eq!(totals.cost.0, rows.iter().map(|r| r.cost.0).sum::<i64>());
        let sum = |pick: fn(&TokenSums) -> i64| rows.iter().map(|r| pick(&r.tokens)).sum::<i64>();
        assert_eq!(totals.tokens.input, sum(|t| t.input));
        assert_eq!(totals.tokens.output, sum(|t| t.output));
        assert_eq!(totals.tokens.cache_read, sum(|t| t.cache_read));
        assert_eq!(totals.tokens.cache_write, sum(|t| t.cache_write));
        totals
    };
    let all = check(SessionFilter::default());
    assert_eq!(all.sessions, 3);
    assert_eq!(all.cost, MicroUsd(10_000_000), "the subagent counts once");
    assert_eq!(
        check(SessionFilter {
            project: Some(e.proj_a),
            ..SessionFilter::default()
        })
        .sessions,
        2
    );
    assert_eq!(
        check(SessionFilter {
            family: Some(ModelFamily::Sonnet),
            ..SessionFilter::default()
        })
        .cost,
        MicroUsd(6_000_000),
        "a family keeps the whole tree's cost"
    );
    assert_eq!(
        check(SessionFilter {
            live_only: true,
            ..SessionFilter::default()
        })
        .sessions,
        1
    );
    // The branch is searched too.
    let branch = SessionFilter {
        search: Some("feature/pa".into()),
        ..SessionFilter::default()
    };
    assert_eq!(check(branch.clone()).sessions, 1);
    let found =
        list_sessions(&e.store, &ctx, &branch, SessionSort::Cost, None, None, &[]).expect("list");
    assert_eq!(ids(&found), [main]);
    let range = TimeRange::new(ts(T0 + DAY), ts(T0 + 4 * DAY));
    let ranged = check(SessionFilter {
        range: Some(range),
        ..SessionFilter::default()
    });
    assert_eq!(ranged.cost, MicroUsd(4_000_000));
    // No running session: nothing, without a query.
    let none = session_totals(
        &e.store,
        &ctx,
        &SessionFilter {
            live_only: true,
            ..SessionFilter::default()
        },
        &[],
    )
    .expect("totals");
    assert_eq!((none.sessions, none.cost), (0, MicroUsd(0)));
    let _ = (second, third);
}

#[test]
fn sessions_sort_ascending_and_page_both_ways() {
    let e = Env::new();
    let (main, _, second, third) = week_fixture(&e);
    e.meta(main, T0 + HOUR, T0 + 5 * HOUR, None);
    e.meta(second, T0 + 2 * DAY, T0 + 2 * DAY + HOUR, None);
    e.meta(third, T0 + 3 * DAY, T0 + 3 * DAY + 2 * HOUR, None);
    let cals = [cal(0.5, 0.9, 3)];
    let zone = FixedZone::utc();
    let ctx = e.ctx(&cals, &zone, T0 + 4 * DAY);
    attribution::refresh(&e.store, e.account, &cals, ctx.now, true, true).expect("refresh");
    let list = |order: SessionOrder, cursor: Option<&str>, limit: Option<u32>| {
        list_sessions(
            &e.store,
            &ctx,
            &SessionFilter::default(),
            order,
            cursor,
            limit,
            &[],
        )
        .expect("list")
    };

    let down = ids(&list(SessionSort::Cost.into(), None, None));
    let mut up = ids(&list(asc(SessionSort::Cost), None, None));
    assert_eq!(up, [second, third, main]);
    up.reverse();
    assert_eq!(up, down);

    // Page of one, ascending.
    let mut cursor: Option<String> = None;
    let mut paged = Vec::new();
    loop {
        let p = list(asc(SessionSort::Cost), cursor.as_deref(), Some(1));
        paged.extend(ids(&p));
        match p.next {
            Some(c) => cursor = Some(c),
            None => break,
        }
    }
    assert_eq!(paged, [second, third, main]);

    assert_eq!(
        ids(&list(SessionSort::Duration.into(), None, None)),
        [main, third, second],
        "longest first"
    );
    assert_eq!(
        ids(&list(asc(SessionSort::Duration), None, None)),
        [second, third, main]
    );
    assert_eq!(
        ids(&list(asc(SessionSort::LastActive), None, None)),
        [main, second, third]
    );
}

#[test]
fn impact_ascending_keeps_sessions_without_a_share_last() {
    let e = Env::new();
    let (main, _, second, third) = week_fixture(&e);
    // A session after the weekly window: no share.
    let late = e.session("dddddddd-4444", e.proj_b, Some("Later"));
    e.use_(late, e.opus, T0 + WEEK + DAY, 0.5, 0);
    let cals = [cal(0.5, 0.9, 3)];
    let zone = FixedZone::utc();
    let ctx = e.ctx(&cals, &zone, T0 + WEEK + 2 * DAY);
    attribution::refresh(&e.store, e.account, &cals, ctx.now, true, true).expect("refresh");
    let order = |dir| SessionOrder {
        by: SessionSort::Impact,
        dir,
    };
    let page = |dir| {
        list_sessions(
            &e.store,
            &ctx,
            &SessionFilter::default(),
            order(dir),
            None,
            None,
            &[],
        )
        .expect("list")
    };
    let up = page(SortDir::Asc);
    assert_eq!(up.items.last().map(|s| s.id), Some(late));
    assert!(up.items.last().is_some_and(|s| s.weekly_percent.is_none()));
    let down = page(SortDir::Desc);
    assert_eq!(down.items.last().map(|s| s.id), Some(late));
    assert_eq!(down.items[0].id, main);
    let _ = (second, third);
}

#[test]
fn session_detail_has_models_subagent_times_and_effort_spans() {
    let e = Env::new();
    let (main, agent, _, _) = week_fixture(&e);
    e.meta(agent, T0 + HOUR + 5 * MIN, T0 + HOUR + 20 * MIN, None);
    let cals = [];
    let zone = FixedZone::utc();
    let ctx = e.ctx(&cals, &zone, T0 + 4 * DAY);
    e.store
        .writer()
        .call(move |c| {
            c.execute(
                "INSERT INTO session_attrs (session_id, kind, value, first_ts, last_ts)
                 VALUES (?1, 'effort', 'high', ?2, ?3)",
                rusqlite::params![main.0, T0 + HOUR, T0 + 2 * HOUR],
            )?;
            Ok(())
        })
        .expect("attr");
    let d = get_session(&e.store, &ctx, main, &[])
        .expect("get")
        .expect("found");
    let models: Vec<(&str, i64)> = d
        .by_model
        .iter()
        .map(|m| (m.model.as_str(), m.cost.0))
        .collect();
    assert_eq!(
        models,
        [
            ("claude-opus-5-5", 4_000_000),
            ("claude-sonnet-5-5", 2_000_000)
        ]
    );
    assert_eq!(
        d.by_model.iter().map(|m| m.tokens).sum::<i64>(),
        d.session.tokens.total()
    );
    assert_eq!(d.subagents[0].first_ts, Some(ts(T0 + HOUR + 5 * MIN)));
    assert_eq!(d.subagents[0].last_ts, Some(ts(T0 + HOUR + 20 * MIN)));
    assert_eq!(d.efforts.len(), 1);
    assert_eq!(d.efforts[0].level, "high");
    assert_eq!(
        (d.efforts[0].first_ts, d.efforts[0].last_ts),
        (ts(T0 + HOUR), ts(T0 + 2 * HOUR))
    );
}

#[test]
#[allow(clippy::too_many_lines)] // one fixture, three readers: list, totals and export
fn project_totals_match_the_list_and_the_export() {
    let e = Env::new();
    week_fixture(&e);
    let cals = [cal(0.5, 0.9, 3)];
    let zone = FixedZone::utc();
    let ctx = e.ctx(&cals, &zone, T0 + 4 * DAY);
    attribution::refresh(&e.store, e.account, &cals, ctx.now, true, true).expect("refresh");
    let filter = ProjectFilter::default();
    let totals = project_totals(&e.store, &ctx, &filter, &[]).expect("totals");
    let rows = list_projects(
        &e.store,
        &ctx,
        &filter,
        ProjectSort::Cost,
        None,
        None,
        &[],
        &[],
    )
    .expect("list")
    .items;
    assert_eq!(totals.projects as usize, rows.len());
    assert_eq!(
        totals.sessions,
        rows.iter().map(|r| r.sessions).sum::<u32>()
    );
    assert_eq!(totals.cost.0, rows.iter().map(|r| r.cost.0).sum::<i64>());
    assert!(
        rows.iter().all(|r| r.tokens.is_none()),
        "the list shows no tokens and does not sum them"
    );
    // The export's pages carry them, and they add up to the summary.
    let full = list_projects_for_export(&e.store, &ctx, &filter, None, None, &[])
        .expect("export rows")
        .items;
    let tokens: Vec<_> = full.iter().map(|r| r.tokens.expect("tokens")).collect();
    assert_eq!(
        totals.tokens.total(),
        tokens.iter().map(TokenSums::total).sum::<i64>()
    );
    assert_eq!(totals.sessions, 3);
    let top = full.iter().max_by_key(|r| r.cost.0).expect("rows");
    assert_eq!(
        top.tokens.expect("tokens").input,
        300,
        "three events of 100 input tokens"
    );

    // The export holds the same rows: its cost column adds up to the summary.
    let req = ExportRequest::Projects {
        filter: filter.clone(),
    };
    let opts = ExportOptions {
        hide_paths: false,
        locale: Locale::En,
        temp: &[],
        live: &[],
    };
    let json = export(&e.store, &ctx, &req, ExportFormat::Json, &opts).expect("json");
    let v: serde_json::Value = serde_json::from_slice(&json).expect("json");
    let items = v["rows"].as_array().expect("rows");
    assert_eq!(items.len(), totals.projects as usize);
    #[allow(clippy::cast_precision_loss)]
    let want = totals.cost.0 as f64 / 1e6;
    let got: f64 = items
        .iter()
        .map(|r| r["cost_usd"].as_f64().expect("cost"))
        .sum();
    assert!((got - want).abs() < 1e-9, "{got} vs {want}");
    // Most recently active first, as the page's default.
    assert_eq!(items[0]["project"], "beta");
    assert_eq!(items[1]["project_path"], "d:/work/alpha");
    let csv = export(
        &e.store,
        &ctx,
        &req,
        ExportFormat::Csv,
        &ExportOptions {
            hide_paths: true,
            locale: Locale::Tr,
            ..opts
        },
    )
    .expect("csv");
    let text = String::from_utf8(csv).expect("utf-8");
    assert!(
        text.trim_start_matches('\u{feff}')
            .starts_with("Proje;Oturum;Son etkinlik;"),
        "{text}"
    );
    assert!(!text.contains("d:/work"), "paths hidden");
    // The sessions export with a live-only filter keeps the running session.
    let live = ["cccccccc-3333".to_owned()];
    let sessions = export(
        &e.store,
        &ctx,
        &ExportRequest::Sessions {
            filter: SessionFilter {
                live_only: true,
                ..SessionFilter::default()
            },
        },
        ExportFormat::Json,
        &ExportOptions {
            live: &live,
            ..opts
        },
    )
    .expect("json");
    let v: serde_json::Value = serde_json::from_slice(&sessions).expect("json");
    assert_eq!(v["rows"].as_array().map(Vec::len), Some(1));
}

#[test]
fn projects_sort_ascending_and_mark_running_ones() {
    let e = Env::new();
    week_fixture(&e);
    let cals = [cal(0.5, 0.9, 3)];
    let zone = FixedZone::utc();
    let ctx = e.ctx(&cals, &zone, T0 + 4 * DAY);
    // A running subagent marks its main session's project.
    let live = ["agent-x".to_owned()];
    let up = list_projects(
        &e.store,
        &ctx,
        &ProjectFilter::default(),
        ProjectOrder {
            by: ProjectSort::Cost,
            dir: SortDir::Asc,
        },
        None,
        Some(1),
        &[],
        &live,
    )
    .expect("list");
    assert_eq!(up.items[0].name, "beta");
    assert!(!up.items[0].live);
    let rest = list_projects(
        &e.store,
        &ctx,
        &ProjectFilter::default(),
        ProjectOrder {
            by: ProjectSort::Cost,
            dir: SortDir::Asc,
        },
        up.next.as_deref(),
        Some(1),
        &[],
        &live,
    )
    .expect("list");
    assert_eq!(rest.items[0].name, "alpha");
    assert!(rest.items[0].live);
    assert!(rest.next.is_none());
    let tree = project_tree(
        &e.store,
        &ctx,
        &ProjectFilter::default(),
        ProjectSort::Cost,
        &[],
        &live,
    )
    .expect("tree");
    let alpha = tree
        .nodes
        .iter()
        .find_map(|n| n.project.as_ref().filter(|p| p.name == "alpha"))
        .expect("alpha");
    assert!(alpha.live);
}

#[test]
fn project_detail_follows_the_range_but_not_its_weeks() {
    let e = Env::new();
    let (_, _, second, _) = week_fixture(&e);
    let cals = [cal(0.5, 0.9, 3)];
    let zone = FixedZone::utc();
    let ctx = e.ctx(&cals, &zone, T0 + 4 * DAY);
    attribution::refresh(&e.store, e.account, &cals, ctx.now, true, true).expect("refresh");
    let all = get_project(&e.store, &ctx, e.proj_a, None, &[])
        .expect("get")
        .expect("found");
    assert_eq!(all.project.cost, MicroUsd(7_000_000));
    assert_eq!(all.models.len(), 2);

    // Only the second session's day: one session, one model, the same weeks.
    let day = TimeRange::new(ts(T0 + 2 * DAY), ts(T0 + 3 * DAY));
    let ranged = get_project(&e.store, &ctx, e.proj_a, Some(day), &[])
        .expect("get")
        .expect("found");
    assert_eq!(ranged.project.cost, MicroUsd(1_000_000));
    assert_eq!(ranged.project.sessions, 1);
    assert_eq!(ranged.models.len(), 1);
    assert_eq!(
        ranged.top_sessions.iter().map(|s| s.id).collect::<Vec<_>>(),
        [second]
    );
    assert_eq!(ranged.weeks, all.weeks, "the trend ignores the range");
    assert_eq!(ranged.project.trend, all.project.trend);

    // Nothing in the range: it still opens, with zero totals.
    let empty = TimeRange::new(ts(T0 + 10 * DAY), ts(T0 + 11 * DAY));
    let quiet = get_project(&e.store, &ctx, e.proj_a, Some(empty), &[])
        .expect("get")
        .expect("found");
    assert_eq!(quiet.project.name, "alpha");
    assert_eq!(
        (quiet.project.cost, quiet.project.sessions),
        (MicroUsd(0), 0)
    );
    assert!(quiet.models.is_empty() && quiet.top_sessions.is_empty());
    assert!(
        get_project(&e.store, &ctx, ProjectId(9_999), None, &[])
            .expect("get")
            .is_none()
    );
}

#[test]
fn project_dir_and_choices() {
    let e = Env::new();
    week_fixture(&e);
    let unresolved = e
        .store
        .writer()
        .upsert_project(crate::domain::ProjectSpec {
            account_id: e.account,
            path_norm: "unresolved:D--tmp-x".into(),
            display_name: "x".into(),
            display_path: None,
        })
        .expect("project");
    let cals = [];
    let zone = FixedZone::utc();
    let ctx = e.ctx(&cals, &zone, T0 + 4 * DAY);
    assert_eq!(
        project_dir(&e.store, &ctx, e.proj_a)
            .expect("dir")
            .as_deref(),
        Some("d:/work/alpha")
    );
    assert_eq!(project_dir(&e.store, &ctx, unresolved).expect("dir"), None);
    assert_eq!(
        project_dir(&e.store, &ctx, ProjectId(9_999)).expect("dir"),
        None
    );

    let names = |temp: &[String]| -> Vec<String> {
        project_choices(&e.store, &ctx, temp)
            .expect("choices")
            .into_iter()
            .map(|c| c.name)
            .collect()
    };
    // Sessions' last activity orders them; a project without sessions is left out (ADR-089).
    let s = e.session("eeeeeeee-5555", e.proj_b, None);
    e.meta(s, T0 + 3 * DAY, T0 + 3 * DAY, None);
    let a = e.session("ffffffff-6666", e.proj_a, None);
    e.meta(a, T0 + DAY, T0 + DAY, None);
    assert_eq!(names(&[]), ["beta", "alpha"]);
    let temp = crate::queries::temp_like_patterns(&["work/BE*".to_owned()], |_| None);
    assert_eq!(names(&temp), ["alpha"]);
}

#[test]
fn a_slot_or_a_span_leaves_the_window_share_out() {
    let e = Env::new();
    let (main, ..) = week_fixture(&e);
    let cals = [cal(0.5, 0.9, 3)];
    let zone = FixedZone::utc();
    let ctx = e.ctx(&cals, &zone, T0 + WEEK + 2 * DAY);
    attribution::refresh(&e.store, e.account, &cals, ctx.now, true, true).expect("refresh");
    let row = |filter: &SessionFilter| {
        list_sessions(&e.store, &ctx, filter, SessionSort::Cost, None, None, &[])
            .expect("list")
            .items
            .into_iter()
            .find(|s| s.id == main)
            .expect("main is listed")
    };
    let all = row(&SessionFilter::default());
    assert!(all.weekly_percent.is_some(), "the fixture has a share");
    let span = SessionFilter {
        span: Some(TimeRange::new(ts(T0), ts(T0 + WEEK))),
        ..SessionFilter::default()
    };
    let day = SessionFilter {
        slot: Some(WeekSlot {
            weekday: None,
            hour: u8::try_from(((T0 + HOUR) / HOUR).rem_euclid(24)).expect("hour"),
        }),
        ..SessionFilter::default()
    };
    for filter in [span, day] {
        let r = row(&filter);
        assert_eq!(
            r.weekly_percent, None,
            "a share cannot be cut by hour or day"
        );
        assert_eq!(r.session_percent, None);
        assert!(r.impact_basis.is_none());
    }
}
