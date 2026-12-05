use super::*;
use crate::{Session, chat, view, wake::Wake};

fn business_turn(session: u64, goal: &str, steps: &[&str], completed: &str) -> Value {
    let work: Vec<_> = steps.iter().map(|step| json!({
        "role": "backend", "title": format!("核对{step}"), "detail": "显示结果", "targets": [step]
    })).collect();
    let plan = json!({"goal":goal, "acceptance":[format!("能{goal}")], "journey":["打开面板"], "work":work});
    json!({"mode":"Business", "session":session, "user":goal, "model":"fixture", "actual":"fixture",
        "failed":false, "response":plan.to_string(), "plan":plan, "completed_at":completed})
}

fn scopes(session: &Session) -> BTreeMap<&'static str, Value> {
    view::scopes(session).into_iter().collect()
}

fn pending_requirements(session: &Session) -> Vec<Value> {
    crate::decisions::view(session)["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|item| item["kind"] == "requirement")
        .cloned()
        .collect()
}

#[test]
fn pending_requirement_follows_its_todo_and_latest_plan_only_in_the_current_chat() {
    let first = business_turn(0, "查订单", &["A1"], "2001-01-01T00:00:00Z");
    let second = business_turn(0, "查订单进度", &["A3", "A2", "A3"], "2002-01-01T00:00:00Z");
    let mut failed = second.clone();
    failed["failed"] = json!(true);
    let mut no_plan = second.clone();
    no_plan["plan"] = Value::Null;
    let mut technical = second.clone();
    technical["mode"] = json!("Plan");
    let mut s = Session::new(Wake::channel().2);
    s.prefs.chat = serde_json::from_value(json!({
        "turns":[first, failed, second, failed, no_plan, technical]
    }))
    .unwrap();
    let later = s.prefs.chat.turns.split_off(1);
    let requirement = s.prefs.chat.turns[0].requirement.clone();
    let mut expected = json!({
        "key":format!("requirement:{requirement}:1"), "kind":"requirement", "title":"查订单",
        "why":"方案第 1 版还没有加入待办", "steps":["A1"], "tone":"accent",
        "since":"2001-01-01T00:00:00Z", "target":{"page":"chat"}
    });
    assert_eq!(pending_requirements(&s), [expected.clone()]);
    chat::import_work(&mut s, 0, 0).unwrap();
    s.prefs.todos[0].checked = false;
    expected["target"] = json!({"page":"todo"});
    expected["why"] = json!("方案第 1 版的工作项已在待办清单，等你审阅并派工");
    assert_eq!(pending_requirements(&s), [expected]);

    s.prefs.chat.turns.extend(later);
    assert_eq!(
        pending_requirements(&s),
        [json!({
            "key":format!("requirement:{requirement}:2"), "kind":"requirement", "title":"查订单进度",
            "why":"方案第 2 版还没有加入待办", "steps":["A2","A3"], "tone":"accent",
            "since":"2002-01-01T00:00:00Z", "target":{"page":"chat"}
        })]
    );
    chat::new_conversation(&mut s);
    assert!(pending_requirements(&s).is_empty());
    assert_eq!(scopes(&s)["requirements"]["items"][0]["id"], requirement);
}

#[test]
fn split_and_mixed_dispatches_preserve_versions_and_step_history_after_restart() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("project");
    let storage = tmp.path().join("tasks");
    fs::create_dir_all(repo.join("docs")).unwrap();
    let map = repo.join("docs/arch-map.json");
    let mut nodes = Vec::new();
    for id in ["A1", "A2", "A3", "A4"] {
        let file = format!("{id}.rs");
        fs::write(repo.join(&file), "pub fn run() {}").unwrap();
        nodes.push(json!({"id":id, "title":"核对", "code":[format!("{file}:run")]}));
    }
    fs::write(
        &map,
        json!({"schema":2,"project":"fixture","root":".",
        "stages":[{"id":"A","main":true,"name":"流程","nodes":nodes}]})
        .to_string(),
    )
    .unwrap();
    git(&repo, &["init", "-b", "fixture"]);
    git(&repo, &["add", "."]);
    git(
        &repo,
        &[
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@localhost",
            "commit",
            "-m",
            "fixture",
        ],
    );
    let mut s = Session::new(Wake::channel().2);
    s.project = Some(Project::open(&map).unwrap());
    s.prefs.roles.insert(
        "backend".into(),
        RoleSetting {
            provider: "codex".into(),
            model: "fixture".into(),
            effort: "high".into(),
            reviewer: "human".into(),
            review_agent: manual(),
            review_model: String::new(),
            review_effort: String::new(),
        },
    );
    let old = business_turn(0, "旧目标", &["A4"], "2000-01-01T00:00:00.000Z");
    let mut failed = old.clone();
    failed["failed"] = json!(true);
    let draft = business_turn(0, "查订单", &["A1", "A2"], "2001-01-01T00:00:00.000Z");
    let other = business_turn(1, "查库存", &["A4"], "2002-01-01T00:00:00.000Z");
    s.prefs.chat = serde_json::from_value(json!({"turns":[old, failed, draft, other]})).unwrap();
    s.chat.mode = chat::Mode::Business;
    let requirement = s.prefs.chat.turns[0].id.clone();
    let turn = s.prefs.chat.turns[2].id.clone();
    let chat_only = scopes(&s);
    assert_eq!(chat_only["chat"]["turns"][2]["requirement"], requirement);
    let orders = &chat_only["requirements"]["items"][1];
    assert_eq!(
        orders,
        &json!({"id":requirement, "version":2, "goal":"查订单", "acceptance":["能查订单"],
        "steps":["A1","A2"], "tasks":[],
        "status":{"state":"open","text":"第 2 版还没派工","tone":"neutral","version":2,"total":1}})
    );

    let mut dispatched = Vec::new();
    let direct =
        Review::prepare_source(s.project.as_ref().unwrap(), &s.prefs, &storage, Some(2)).unwrap();
    assert_eq!(direct.requirements[&2].items, ["核对A1", "核对A2"]);
    assert!(
        direct
            .entries
            .iter()
            .all(|e| e.turn.as_ref() == Some(&turn))
    );
    for item in 0..2 {
        chat::import_work(&mut s, 2, item).unwrap();
        s.prefs.todos[0].turn = None;
        chat::import_work(&mut s, 2, item).unwrap();
        let p = s.project.as_ref().unwrap();
        assert_eq!(s.prefs.todos[0].turn.as_ref(), Some(&turn));
        s.prefs.todos[0].turn = Some(requirement.clone());
        assert_eq!(
            Review::prepare_in(p, &s.prefs, &storage).err().as_deref(),
            Some("方案记录已变化，请重新加入待办。")
        );
        s.prefs.todos[0].turn = Some(turn.clone());
        let review = Review::prepare_in(p, &s.prefs, &storage).unwrap();
        let source = &review.origins[&2];
        assert_eq!(source["turn"], turn);
        assert_eq!(source["requirement"], requirement);
        assert_eq!(source["version"], 2);
        assert_eq!(source["goal"], "查订单");
        let task = review.freeze(p, &s.prefs, &storage).unwrap();
        let path = storage.join(&task);
        TaskHost::open(&path).unwrap();
        let config: Value =
            serde_json::from_slice(&fs::read(path.join("v31-host.json")).unwrap()).unwrap();
        assert_eq!(
            config["requirements"],
            json!([{"requirement":requirement, "version":2,
            "goal":"查订单", "items":[format!("核对A{}", item+1)]}])
        );
        s.tasks = list_in(&map, &repo, &storage);
        assert!(pending_requirements(&s).is_empty());
        dispatched.push(task);
        s.prefs.todos.clear();
    }

    // A later version targets only A3. The two earlier tasks still contribute A1 and A2.
    let third = business_turn(0, "查订单进度", &["A3"], "2003-01-01T00:00:00.000Z");
    let mut saved = serde_json::to_value(&s.prefs.chat).unwrap();
    saved["turns"].as_array_mut().unwrap().push(third);
    s.prefs.chat = serde_json::from_value(saved).unwrap();
    assert_eq!(
        pending_requirements(&s)[0]["key"],
        format!("requirement:{requirement}:3")
    );
    let undispatched = &scopes(&s)["requirements"]["steps"]["A1"];
    assert_eq!(undispatched["state"], "open");
    assert_eq!(undispatched["text"], "第 3 版还没派工");
    chat::import_work(&mut s, 4, 0).unwrap();
    chat::import_work(&mut s, 3, 0).unwrap();
    let p = s.project.as_ref().unwrap();
    let mixed = Review::prepare_in(p, &s.prefs, &storage)
        .unwrap()
        .freeze(p, &s.prefs, &storage)
        .unwrap();
    s.tasks = list_in(&map, &repo, &storage);
    let both = scopes(&s);
    let orders = both["requirements"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == requirement)
        .unwrap();
    assert_eq!(orders["goal"], "查订单进度");
    assert_eq!(orders["version"], 3);
    assert_eq!(orders["acceptance"], json!(["能查订单进度"]));
    assert_eq!(orders["steps"], json!(["A1", "A2", "A3", "A4"]));
    assert_eq!(
        orders["status"],
        json!({"state":"waiting", "text":"可以启动这个阶段",
        "tone":"warn", "version":3, "passed":0, "total":2})
    );
    let tasks = orders["tasks"].as_array().unwrap();
    assert_eq!(tasks.len(), 3);
    for link in tasks {
        let card = both["tasks"]["cards"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"] == link["task"])
            .unwrap();
        assert_eq!(link["state"], card["phase"]);
        assert_eq!(link["tone"], card["tone"]);
        assert_eq!(link["title"], card["title"]);
        assert_eq!(link["next"], "可以启动这个阶段");
        if link["task"] == mixed {
            assert_eq!(link["version"], 3);
            assert_eq!(card["requirements"].as_array().unwrap().len(), 2);
        } else {
            assert!(dispatched.iter().any(|id| link["task"] == *id));
            assert_eq!(card["requirements"], json!([{"goal":"查订单","version":2}]));
        }
    }

    let mut restarted = Session::new(Wake::channel().2);
    restarted.tasks = list_in(&map, &repo, &storage);
    restarted.open_task(&dispatched[1]);
    let task_only = scopes(&restarted);
    assert_eq!(
        task_only["task"]["requirements"],
        json!([{"goal":"查订单","version":2,"items":["核对A2"]}])
    );
    assert_eq!(
        task_only["task"]["stages"][0]["acceptance"],
        json!([{"key":"1","text":"能查订单","verdict":null,"reason":null}])
    );
    let rows = task_only["requirements"]["items"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    let frozen = rows.iter().find(|row| row["id"] == requirement).unwrap();
    let mut expected = orders.clone();
    expected["acceptance"] = json!([]);
    for task in expected["tasks"].as_array_mut().unwrap() {
        task["title"] = json!(format!("按第 {} 版派出的任务", task["version"]));
    }
    assert_eq!(frozen, &expected);
    s.prefs.chat.turns.truncate(4);
    let restored_chat = scopes(&s);
    let partial = restored_chat["requirements"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == requirement)
        .unwrap();
    assert_eq!(partial["version"], 2);
    assert_eq!(partial["status"]["version"], 3);
    assert_eq!(partial["goal"], "查订单");
    assert_eq!(partial["tasks"], orders["tasks"]);

    for detail in s.project.as_mut().unwrap().details.values_mut() {
        detail["title"] = json!(" ");
    }
    for item in scopes(&s)["requirements"]["items"].as_array().unwrap() {
        for task in item["tasks"].as_array().unwrap() {
            assert_eq!(
                task["title"],
                format!("按第 {} 版派出的任务", task["version"])
            );
        }
    }

    // Stock version 2 shares its version number with orders and its requirement ID with frozen stock version 1.
    let stock = &s.prefs.chat.turns[3];
    let revised_stock = business_turn(1, "查实时库存", &["A4"], "2004-01-01T00:00:00.000Z");
    restarted.prefs.chat = serde_json::from_value(json!({
        "session":1, "turns":[stock, revised_stock]
    }))
    .unwrap();
    assert_eq!(
        pending_requirements(&restarted)[0]["key"],
        format!("requirement:{}:2", stock.requirement)
    );
}
