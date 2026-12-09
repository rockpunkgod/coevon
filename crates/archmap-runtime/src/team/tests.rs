use super::{
    brief::Evidence,
    config::*,
    handoff::{Handoff, SCHEMA},
    machine::{Machine, Phase},
    templates::{edge, Template},
};
use serde_json::{json, Value};
fn h(routes: &[(Kind, &str)]) -> Handoff {
    Handoff::parse(&json!({"summary":"OK","files":[],"status":"done","next":routes.iter().map(|(k,to)|json!({"to":to,"kind":k,"task":"work","files":[]})).collect::<Vec<_>>()}).to_string()).unwrap()
}
#[test]
fn versioned_templates_and_paths() {
    for t in [
        Template::default(),
        Template::Solo,
        Template::LeadTwoWorkers,
        Template::CrossReview,
    ] {
        let c = t.config();
        assert_eq!(Config::parse(&serde_json::to_vec(&c).unwrap()).unwrap(), c);
    }
    let template = serde_json::to_value(Template::default().config()).unwrap();
    for (path, value, expected) in [
        ("/members/0/client", json!("gemini"), "members[0].client"),
        (
            "/members/0/permission",
            json!("ws"),
            "members[0].permission",
        ),
        ("/members/0/id", json!("implement"), "members[1].id"),
        (
            "/members/1/deny/0",
            json!("../secret"),
            "members[1].deny[0]",
        ),
        ("/members/1/maxSeconds", json!(0), "members[1].maxSeconds"),
        ("/edges/0/to", json!("missing"), "edges[0].to"),
        ("/guards/worktree", json!(false), "guards.worktree"),
        ("/guards/confirmMerge", json!(false), "guards.confirmMerge"),
        ("/guards/maxHandoffs", json!(0), "guards.maxHandoffs"),
        ("/guards/maxPair", json!("1"), "guards.maxPair"),
        ("/version", json!(2), "version"),
    ] {
        let mut v = template.clone();
        *v.pointer_mut(path).unwrap() = value;
        assert!(
            Config::parse(&serde_json::to_vec(&v).unwrap())
                .unwrap_err()
                .starts_with(&format!("TEAM_CONFIG_INVALID: {expected}")),
            "{path}"
        );
    }
    let mut c = Template::Solo.config();
    c.members[0].client = Client::Antigravity;
    assert!(c.validate().unwrap_err().contains("Antigravity"));
    c.members[0].permission = Permission::Ro;
    assert!(c.validate().unwrap_err().contains("entry"));
    let mut c = Template::default().config();
    c.edges.push(c.edges[0].clone());
    assert!(c.validate().unwrap_err().contains("duplicate"));
    c.edges.retain(|e| e.from != "lead");
    assert!(c.validate().unwrap_err().contains("unreachable"));
}
#[test]
fn scope_matches_segments_denies_first_and_folds_windows_case() {
    let mut c = Template::Solo.config();
    let m = &mut c.members[0];
    m.allow = vec!["src/**/*.rs".into(), "README.?d".into()];
    m.deny.push("src/private/**".into());
    for p in ["src/a.rs", "src/nested/a.rs", "src/[id]/a.rs", "README.md"] {
        assert!(m.permits(p), "{p}")
    }
    for p in [
        "src/private/a.rs",
        "../src/a.rs",
        "src/.git/a.rs",
        "src\\x.rs",
        "README.long",
        "a/src/a.rs",
    ] {
        assert!(!m.permits(p), "{p}")
    }
    assert_eq!(m.permits("SRC/A.RS"), cfg!(windows));
}
#[test]
fn handoff_matches_schema_at_unicode_boundary_and_rejects_unknown_fields() {
    let schema: Value = serde_json::from_str(SCHEMA).unwrap();
    let mut v = serde_json::to_value(h(&[(Kind::Handoff, "other")])).unwrap();
    for (object, shape) in [
        (&v, &schema),
        (&v["next"][0], &schema["properties"]["next"]["items"]),
    ] {
        assert_eq!(shape["additionalProperties"], false);
        for key in shape["required"].as_array().unwrap() {
            assert!(object.get(key.as_str().unwrap()).is_some());
        }
        assert_eq!(
            object.as_object().unwrap().len(),
            shape["properties"].as_object().unwrap().len()
        );
    }
    let n = schema["properties"]["summary"]["maxLength"]
        .as_u64()
        .unwrap() as usize;
    assert_eq!(n, 300);
    v["summary"] = json!("🧭".repeat(n));
    assert!(Handoff::parse(&v.to_string()).is_ok());
    v["summary"] = json!("🧭".repeat(n + 1));
    assert!(Handoff::parse(&v.to_string()).is_err());
    v["summary"] = json!("好");
    v["next"][0]["foreign"] = json!(1);
    assert!(Handoff::parse(&v.to_string()).is_err());
}
#[test]
fn machine_fifo_hard_limits_and_one_host_return() {
    use Kind::*;
    let evidence = Evidence::default();
    let mut c = Template::LeadTwoWorkers.config();
    c.guards.max_pair = 1;
    let s = Machine::new(&c, 10).dispatch(&c, 10, false);
    let routes = h(&[(Assign, "second"), (Assign, "implement")]);
    let s = s.finish(&c, &routes, &evidence).dispatch(&c, 11, false);
    assert_eq!(s.current.as_ref().unwrap().member, "second");
    let s = s.finish(&c, &h(&[]), &evidence).dispatch(&c, 11, false);
    assert_eq!(s.current.as_ref().unwrap().member, "implement");
    let mut s = s
        .finish(&c, &h(&[(Handoff, "lead")]), &evidence)
        .dispatch(&c, 11, false);
    for routes in [[(Assign, "implement")], [(Handoff, "lead")]] {
        s = s.finish(&c, &h(&routes), &evidence).dispatch(&c, 11, false);
    }
    assert!(s.returned && s.current.as_ref().unwrap().returned);
    assert_eq!(
        s.current.as_ref().unwrap().return_reason.as_deref(),
        Some("TEAM_PAIR_LIMIT")
    );
    let s = s
        .finish(&c, &h(&[(Assign, "implement")]), &evidence)
        .dispatch(&c, 11, false);
    assert!(matches!(s.phase, Phase::Stopped(_)));
    c.guards.max_handoffs = 1;
    let s = Machine::new(&c, 0)
        .dispatch(&c, 0, false)
        .finish(&c, &h(&[(Assign, "second")]), &evidence)
        .dispatch(&c, 0, false)
        .finish(&c, &h(&[(Handoff, "lead")]), &evidence)
        .dispatch(&c, 0, false);
    assert_eq!(s.handoffs, 1);
    assert!(matches!(s.phase, Phase::Stopped(_)));
    let s = Machine::new(&c, 0);
    assert!(matches!(
        s.dispatch(&c, s.deadline_ms, false).phase,
        Phase::Stopped(_)
    ));
    assert!(matches!(s.dispatch(&c, 0, true).phase, Phase::Stopped(_)));
}
#[test]
fn mandatory_review_completion_and_duplicate_delivery() {
    let mut c = Template::CrossReview.config();
    let s = Machine::new(&c, 0).dispatch(&c, 0, false);
    let e = Evidence::default();
    let mut routed = c.clone();
    routed.members.push(super::templates::member(
        "fix",
        "Fix",
        Client::Codex,
        Permission::Ws,
    ));
    routed.edges.push(edge("review", Kind::Rework, "fix"));
    let repair = s
        .finish(&routed, &h(&[]), &e)
        .dispatch(&routed, 0, false)
        .finish(&routed, &h(&[(Kind::Rework, "fix")]), &e)
        .dispatch(&routed, 0, false);
    assert!(matches!(
        repair.finish(&routed, &h(&[]), &e).phase,
        Phase::Blocked(_)
    ));
    let review = s.finish(&c, &h(&[]), &e).dispatch(&c, 0, false);
    assert_eq!(review.current.as_ref().unwrap().member, "review");
    assert_eq!(
        review.finish(&c, &h(&[]), &e).phase,
        Phase::AwaitingConfirmation
    );
    c.edges.push(edge("implement", Kind::Handoff, "review"));
    assert!(matches!(
        s.finish(&c, &h(&[(Kind::Handoff, "review")]), &e).phase,
        Phase::Failed(_)
    ));
    assert!(matches!(
        s.finish(
            &c,
            &h(&[(Kind::Review, "review"), (Kind::Review, "review")]),
            &e
        )
        .phase,
        Phase::Failed(_)
    ));
}

#[test]
fn stable_config_issue_codes_do_not_depend_on_explanation() {
    let template = serde_json::to_value(Template::default().config()).unwrap();
    for (path, value, reason) in [
        ("/members/0/role", json!(""), "empty"),
        ("/members/1/allow", json!([]), "no-writable-scope"),
        ("/members/1/maxSeconds", json!(0), "not-positive"),
        ("/members/1/deny/0", json!("../secret"), "bad-pattern"),
        ("/edges/0/to", json!("missing"), "unknown-member"),
        ("/members/0/permission", json!("ws"), "read-only-client"),
        ("/members/0/id", json!("implement"), "bad-member-id"),
        ("/guards/worktree", json!(false), "worktree-required"),
        (
            "/guards/confirmMerge",
            json!(false),
            "confirmation-required",
        ),
        ("/guards/maxPair", json!("1"), "bad-field"),
        ("/version", json!(2), "bad-version"),
    ] {
        let mut v = template.clone();
        *v.pointer_mut(path).unwrap() = value;
        let bytes = serde_json::to_vec(&v).unwrap();
        let issue = Config::parse_checked(&bytes).unwrap_err();
        assert_eq!(issue.reason, reason, "{path}");
        assert_eq!(issue.code, "TEAM_CONFIG_INVALID");
        assert_eq!(Config::parse(&bytes).unwrap_err(), issue.to_string());
        assert!(!serde_json::to_value(&issue)
            .unwrap()
            .as_object()
            .unwrap()
            .contains_key("explanation"));
    }
    let mut c = Template::Solo.config();
    c.members[0].permission = Permission::Ro;
    assert_eq!(
        Config::parse_checked(&serde_json::to_vec(&c).unwrap())
            .unwrap_err()
            .reason,
        "no-writer"
    );
    let mut c = Template::default().config();
    c.edges.push(c.edges[0].clone());
    assert_eq!(
        Config::parse_checked(&serde_json::to_vec(&c).unwrap())
            .unwrap_err()
            .reason,
        "bad-edge"
    );
    c.edges.retain(|e| e.from != "lead");
    assert_eq!(
        Config::parse_checked(&serde_json::to_vec(&c).unwrap())
            .unwrap_err()
            .reason,
        "unreachable"
    );
    let mut c = Template::CrossReview.config();
    c.edges.retain(|e| e.kind != Kind::Review);
    assert_eq!(
        Config::parse_checked(&serde_json::to_vec(&c).unwrap())
            .unwrap_err()
            .reason,
        "missing-review"
    );
    assert_eq!(Config::parse_checked(b"{").unwrap_err().reason, "bad-json");
}
