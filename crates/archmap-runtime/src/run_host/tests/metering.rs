use super::*;
use crate::journal::LoggedEvent;
use archmap_infra::agents::UsageCounts;
use std::sync::atomic::Ordering;

fn rows(h: &TaskHost, kind: &str) -> Vec<LoggedEvent> {
    let s = h.session().unwrap();
    s.journal
        .events_after(&s.state.plan().task, None, 200)
        .unwrap()
        .into_iter()
        .filter(|r| r.event.kind == kind)
        .collect()
}

fn actions(count: u32) -> RunLimits {
    RunLimits {
        actions: Some(count),
        minutes: None,
    }
}

#[test]
fn success_failure_and_manual_stop_each_save_one_usage_row() {
    let (_temp, h) = fixture();
    let stage = "build";
    assert!(json!(h.frozen_stage(stage).unwrap())
        .get("limits")
        .is_none());
    let cancel = AtomicBool::new(false);
    h.implement_with(stage, &cancel, &mut |_, _, sink| {
        sink(AgentEvent::Elapsed(Duration::from_millis(2550)));
        sink(AgentEvent::Activity("first".into()));
        sink(AgentEvent::Activity("second".into()));
        sink(AgentEvent::Usage {
            counts: UsageCounts {
                input_tokens: Some(11),
                ..Default::default()
            },
            duration_ms: None,
        });
        Ok("交付".into())
    })
    .unwrap();
    h.review_with(stage, &[], &cancel, &mut |_, _, sink| {
        sink(AgentEvent::Elapsed(Duration::from_millis(3100)));
        Err("fixture error".into())
    })
    .unwrap_err();
    h.retry("重新验收").unwrap();
    h.review_with(stage, &[], &cancel, &mut |_, stop, sink| {
        sink(AgentEvent::Activity("started".into()));
        stop.store(true, Ordering::Release);
        sink(AgentEvent::Elapsed(Duration::from_secs(1)));
        Ok(verdict())
    })
    .unwrap_err();
    let usage = rows(&h, "usage");
    assert_eq!(usage.len(), 3);
    for (row, expected) in usage.iter().zip([
        json!({"stage":stage,"attempt":1,"actions":2,"seconds":2,"input_tokens":11}),
        json!({"stage":stage,"attempt":1,"actions":0,"seconds":3}),
        json!({"stage":stage,"attempt":2,"actions":1,"seconds":1}),
    ]) {
        assert!(matches!(row.event.source, Source::Runner));
        assert_eq!(row.event.payload, expected);
    }
    let s = h.session().unwrap();
    assert!(s.state.stopped() && s.state.reviews().is_empty());
    let totals = s
        .journal
        .stage_usage(&s.state.plan().task, None, None)
        .unwrap();
    assert_eq!(json!(totals[stage].usage), json!({"actions":3,"seconds":6}));
    assert!(rows(&h, "limit_reached").is_empty());
}

#[test]
fn action_limit_stops_on_nth_event_and_retry_freezes_replaces_and_clears_it() {
    let (_temp, h) = fixture_with(|_, input| input.get_mut("build").unwrap().limits = actions(2));
    let plan = json!(h.state().unwrap().plan());
    let base_config = fs::read(h.folder.join("v31-host.json")).unwrap();
    let run = |host: &TaskHost, n: u32| {
        let stop = AtomicBool::new(false);
        let result = host.implement_with("build", &stop, &mut |_, cancel, sink| {
            for i in 1..=n {
                assert!(!cancel.load(Ordering::Acquire));
                sink(AgentEvent::Activity("fixture action".into()));
                assert_eq!(cancel.load(Ordering::Acquire), i == n);
            }
            // Even a client that emits a burst and claims success cannot pass this boundary.
            sink(AgentEvent::Activity("late".into()));
            Ok("late delivery".into())
        });
        assert_eq!(result.unwrap_err(), format!("用到了你设的上限：{n} 个动作"));
        let state = host.state().unwrap();
        assert!(state.stopped() && state.deliveries().is_empty() && state.receipt().is_none());
        let hit = rows(host, "limit_reached").pop().unwrap();
        assert_eq!(
            hit.event.payload,
            json!({"stage":"build","attempt":state.attempt(),"kind":"actions","limit":n})
        );
    };
    run(&h, 2);
    assert!(h.retry_with_limits("重做", Some(actions(0))).is_err());
    assert_eq!(h.state().unwrap().attempt(), 1);
    h.retry_with_limits("加一个动作", Some(actions(3))).unwrap();
    let reopened = TaskHost::open(&h.folder).unwrap();
    assert_eq!(reopened.frozen_stage("build").unwrap().limits, actions(3));
    run(&reopened, 3);
    h.retry("沿用").unwrap();
    run(&h, 3);
    h.retry_with_limits("清除", Some(RunLimits::default()))
        .unwrap();
    assert!(h.frozen_stage("build").unwrap().limits.is_empty());
    h.implement_with("build", &AtomicBool::new(false), &mut |_, stop, sink| {
        for _ in 0..5 {
            sink(AgentEvent::Activity("unlimited".into()));
        }
        assert!(!stop.load(Ordering::Acquire));
        Ok("交付".into())
    })
    .unwrap();
    assert_eq!(rows(&h, "limit_reached").len(), 3);
    assert_eq!(rows(&h, "stage_limits").len(), 2);
    assert_eq!(
        rows(&h, "usage")
            .iter()
            .map(|r| r.event.payload["actions"].as_u64().unwrap())
            .collect::<Vec<_>>(),
        [2, 3, 3, 5]
    );
    assert_eq!(
        fs::read(h.folder.join("v31-host.json")).unwrap(),
        base_config
    );
    assert_eq!(json!(h.state().unwrap().plan()), plan);
}

#[test]
fn minute_limit_uses_process_wall_time_across_implementation_and_quiet_review() {
    let (_temp, h) = fixture_with(|_, i| i.get_mut("build").unwrap().limits.minutes = Some(1));
    let cancel = AtomicBool::new(false);
    h.implement_with("build", &cancel, &mut |_, _, sink| {
        sink(AgentEvent::Elapsed(Duration::from_millis(23_250)));
        // The user-set deadline follows the time observed by the host process monitor.
        sink(AgentEvent::Usage {
            counts: Default::default(),
            duration_ms: Some(900_000),
        });
        Ok("交付".into())
    })
    .unwrap();
    h.review_with("build", &[], &cancel, &mut |_, stop, sink| {
        sink(AgentEvent::Elapsed(Duration::from_millis(36_749)));
        assert!(!stop.load(Ordering::Acquire));
        sink(AgentEvent::Elapsed(Duration::from_millis(36_750)));
        assert!(stop.load(Ordering::Acquire));
        Ok(verdict())
    })
    .unwrap_err();
    let usage = rows(&h, "usage");
    assert_eq!(usage.len(), 2);
    assert_eq!(usage[0].event.payload["wall_ms"], 23_250);
    assert_eq!(usage[1].event.payload["actions"], 0);
    assert_eq!(
        rows(&h, "limit_reached")[0].event.payload,
        json!({"stage":"build","attempt":1,"kind":"minutes","limit":1})
    );
    assert!(h.state().unwrap().reviews().is_empty());
}

#[test]
fn a_new_round_hears_every_reason_the_work_was_sent_back_for() {
    let (_temp, h) = fixture();
    let run = |h: &TaskHost, stops: bool| {
        let mut heard = String::new();
        let done = h.implement_with("build", &AtomicBool::new(false), &mut |call, _, _| {
            heard = call.prompt.to_owned();
            if stops {
                Err("stopped".into())
            } else {
                Ok("交付".into())
            }
        });
        assert_eq!(done.is_err(), stops);
        heard
    };
    assert!(!run(&h, true).contains("返工说明"));
    h.retry(" 折扣没有减掉 ").unwrap();
    assert!(run(&h, true).contains("返工说明（第 2 轮）：折扣没有减掉"));
    h.retry("上一轮被打断").unwrap();
    let heard = run(&TaskHost::open(&h.folder).unwrap(), false);
    let first = heard.find("返工说明（第 2 轮）：折扣没有减掉").unwrap();
    assert!(first < heard.find("返工说明（第 3 轮）：上一轮被打断").unwrap());
}
