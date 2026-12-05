use super::*;
use crate::acceptance::{ItemVerdict, Verdict};

fn with_items(two_stages: bool) -> (tempfile::TempDir, TaskHost) {
    fixture_with(|plan, inputs| {
        let build = plan.assignments.get_mut("build").unwrap();
        build.required_tests.clear();
        let input = inputs.get_mut("build").unwrap();
        input.acceptance = ["显示交付状态", "状态变化后可以看到原因"]
            .into_iter()
            .enumerate()
            .map(|(i, text)| AcceptanceItem {
                key: (i + 1).to_string(),
                text: text.into(),
            })
            .collect();
        if two_stages {
            input.reviewer.provider = "manual".into();
            let mut other = build.clone();
            other.role = "design".into();
            other.files = BTreeSet::from(["design.txt".into()]);
            plan.assignments.insert("design".into(), other);
            let other_input = input.clone();
            inputs.insert("design".into(), other_input);
        }
    })
}

fn conclusions(second: Verdict) -> Vec<ItemVerdict> {
    vec![
        ItemVerdict {
            key: "1".into(),
            verdict: Verdict::Passed,
            reason: "已核对状态".into(),
        },
        ItemVerdict {
            key: "2".into(),
            verdict: second,
            reason: "已阅读本阶段的交付记录".into(),
        },
    ]
}

#[test]
fn manual_signoff_requires_all_stages_and_commits_waivers_with_the_receipt() {
    let (_tmp, h) = with_items(true);
    delivery(&h, "delivery.txt").unwrap();
    h.implement_with("design", &AtomicBool::new(false), &mut |_, _, _| {
        Ok("设计已交付".into())
    })
    .unwrap();
    let stamp = h.review_snapshot().unwrap();
    let manual = |stage, items: &[ItemVerdict]| {
        h.manual_review_items(stage, &stamp, "已核对交付", true, &[], items)
    };
    let passed = conclusions(Verdict::Passed);
    assert!(manual("build", &passed[..1])
        .unwrap_err()
        .contains("第 2 条"));
    manual("build", &passed).unwrap();
    assert!(h.accept().unwrap_err().contains("第 2 条"));
    let waiver = |reason: &str| Waiver {
        key: "2".into(),
        reason: reason.into(),
    };
    let reasons = [waiver("现场环境已停止，由负责人确认此次交付范围。")];
    manual("design", &conclusions(Verdict::Failed)).unwrap();
    assert!(!h.state().unwrap().reviews()["design"].passed);
    assert!(h
        .accept_with_waivers(None, &reasons)
        .unwrap_err()
        .contains("第 2 条"));
    manual("design", &conclusions(Verdict::NotApplicable)).unwrap();
    // A pass plus a neutral stage needs no waiver.
    assert!(h.accept().is_ok());
    manual("build", &conclusions(Verdict::Unverifiable)).unwrap();
    manual("design", &conclusions(Verdict::Unverifiable)).unwrap();
    assert!(h.state().unwrap().receipt().is_none());
    assert!(h.accept().unwrap_err().contains("第 2 条"));
    assert!(h.verify_task().unwrap()["issues"]
        .as_array()
        .unwrap()
        .iter()
        .any(|issue| issue["reason"]
            .as_str()
            .is_some_and(|s| s.contains("第 2 条"))));
    assert!(h.accept_with_waivers(None, &[waiver("   ")]).is_err());
    assert!(h
        .accept_with_waivers(None, &[waiver("第一次"), waiver("第二次")])
        .is_err());
    // A waiver cannot override an unrelated snapshot failure or leave a partial audit record.
    assert!(h.accept_with_waivers(Some("old"), &reasons).is_err());
    let redlines = h.redlines().unwrap();
    assert!(redlines
        .iter()
        .any(|r| r.kind == RedlineKind::BusinessAcceptance
            && r.result == crate::TestResult::Unverified
            && r.detail.contains("第 2 条")));
    let receipt = h.accept_with_waivers(Some(&stamp), &reasons).unwrap();
    let reopened = TaskHost::open(&h.folder).unwrap();
    let s = reopened.session().unwrap();
    assert_eq!(s.state.receipt().unwrap().snapshot, receipt.snapshot);
    let events = s.journal.events(&receipt.task, None, 100).unwrap();
    assert_eq!(
        events
            .iter()
            .filter(|e| e.event.kind == "acceptance_waived")
            .count(),
        1
    );
    assert_eq!(events[0].event.kind, "accepted");
    let event = &events[1].event;
    assert!(matches!(event.source, Source::Manual));
    assert_eq!(event.kind, "acceptance_waived");
    assert_eq!(event.payload, json!({"snapshot":stamp,"waivers":reasons}));
    assert_eq!(reopened.verify_task().unwrap()["issues"], json!([]));
    assert!(reopened
        .redlines()
        .unwrap()
        .iter()
        .any(|r| r.kind == RedlineKind::BusinessAcceptance
            && r.result == crate::TestResult::Passed
            && r.detail.contains("人工理由")));
}

#[test]
fn independent_reviewer_must_return_exact_keys_and_reasons() {
    let (_tmp, h) = with_items(false);
    delivery(&h, "delivery.txt").unwrap();
    let valid = json!(conclusions(Verdict::Passed));
    let extra = json!({"key":"3","verdict":"passed","reason":"多余"});
    let blank = json!({"key":"2","verdict":"passed","reason":" "});
    for items in [
        None,
        Some(json!([valid[0]])),
        Some(json!([valid[0], valid[1], extra])),
        Some(json!([valid[0], valid[0]])),
        Some(json!([valid[0], blank])),
    ] {
        let mut response: Value = serde_json::from_str(&verdict()).unwrap();
        if let Some(items) = items {
            response["items"] = items;
        }
        let rejected = h.review_with(
            "build",
            &[],
            &AtomicBool::new(false),
            &mut |call, _, sink| {
                assert!(
                    call.prompt.contains("显示交付状态") && call.prompt.contains("not_applicable")
                );
                sink(AgentEvent::SelfReport(
                    json!({"kind":"claim","passed":true,"items":valid}),
                ));
                Ok(response.to_string())
            },
        );
        assert!(rejected.is_err());
        assert!(h.state().unwrap().reviews().is_empty());
        assert!(h.accept().is_err());
        h.retry("重新独立验收").unwrap();
    }
    let mut response: Value = serde_json::from_str(&verdict()).unwrap();
    assert!(TaskHost::open(&h.folder)
        .unwrap()
        .at_attempt(1)
        .accept()
        .unwrap_err()
        .contains("轮次"));
    response["items"] = json!(conclusions(Verdict::Failed));
    h.review_with("build", &[], &AtomicBool::new(false), &mut |_, _, _| {
        Ok(response.to_string())
    })
    .unwrap();
    assert!(!h.state().unwrap().reviews()["build"].passed);
    response["items"] = valid;
    h.review_with("build", &[], &AtomicBool::new(false), &mut |_, _, _| {
        Ok(response.to_string())
    })
    .unwrap();
    assert!(h.accept().is_ok());
}
