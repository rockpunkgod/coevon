use super::*;
use crate::facts::End;

/// Definitions as the index lists them; `find` names them as the index's symbol query does.
struct Fake(Vec<Function>);
impl Graph for Fake {
    fn find(&self, file: &str, name: &str) -> Result<Vec<Function>, String> {
        Ok(self
            .0
            .iter()
            .filter(|f| {
                f.file == file
                    && (f.name == name
                        || (!name.contains('.') && f.name.rsplit('.').next() == Some(name)))
            })
            .cloned()
            .collect())
    }
    fn functions_in(&self, file: &str) -> Result<Vec<Function>, String> {
        Ok(self.0.iter().filter(|f| f.file == file).cloned().collect())
    }
    fn calls_of(&self, _: &str) -> Result<(Vec<End>, Vec<End>), String> {
        Ok((Vec::new(), Vec::new()))
    }
    fn callers_count(&self, _: &str) -> Result<usize, String> {
        Ok(0)
    }
}

fn def(name: &str, file: &str, line: u64) -> Function {
    Function {
        key: format!("{file}:{name}:{line}"),
        name: name.into(),
        file: file.into(),
        kind: "function".into(),
        line,
        end_line: line + 3,
        linked: true,
    }
}

fn call(a: &Function, b: &Function) -> (String, String) {
    (a.key.clone(), b.key.clone())
}

fn map(steps: Value) -> MapDocument {
    serde_json::from_value(json!({"stages": [{"id": "A", "nodes": steps}]})).unwrap()
}

/// The page's name for a position, with its file and line, to read results by.
fn at(out: &Value, i: &Value) -> String {
    let i = i.as_u64().unwrap() as usize;
    let file = out["f"][i].as_u64().unwrap() as usize;
    format!(
        "{}@{}:{}",
        out["n"][i].as_str().unwrap(),
        out["files"][file].as_str().unwrap(),
        out["l"][i]
    )
}

fn names(out: &Value, list: &Value) -> Vec<String> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|i| at(out, i))
        .collect()
}

#[test]
fn steps_own_what_they_name_with_the_remembered_body_and_the_rest_is_counted() {
    let run_a = def("run", "src/x.c", 10);
    let run_b = def("run", "src/x.c", 40);
    let helper = Function {
        name: "Parser.helper".into(),
        ..def("Parser.helper", "src/x.c", 60)
    };
    let test = def("test_run", "src/tests/t.c", 1);
    let vendored = def("crc", "src/vendor/crc.c", 5);
    let class = Function {
        kind: "class".into(),
        ..def("Parser", "src/x.c", 55)
    };
    let defs = vec![
        run_a.clone(),
        run_b.clone(),
        helper.clone(),
        test.clone(),
        vendored.clone(),
        class,
    ];
    let doc = map(json!([
        {"id": "A1", "title": "run", "code": ["x.c:run", "x.c", "x.c:gone_now"], "code_lines": {"x.c:run": 40}},
        {"id": "A2", "title": "crc", "code": ["vendor/crc.c:crc", "x.c:helper"]},
    ]));
    let pairs = vec![
        call(&run_b, &helper),
        call(&test, &run_b),
        call(&run_b, &vendored),
        call(&run_b, &run_b),
    ];
    let out = offline_drill(
        &doc,
        "src",
        &defs,
        &pairs,
        &Fake(defs.clone()),
        &DrillBudget::default(),
    )
    .unwrap();
    assert_eq!(out["mode"], "full");
    // Only the remembered body of `run`; a whole file names no function; a name the code lost is reported.
    assert_eq!(names(&out, &out["own"]["A1"]), ["run@x.c:40"]);
    assert_eq!(out["gone"]["A1"], json!(["x.c:gone_now"]));
    // A step may name code a first map would set aside: it is carried all the same. Tests and classes are not.
    assert_eq!(
        names(&out, &out["own"]["A2"]),
        ["crc@vendor/crc.c:5", "Parser.helper@x.c:60"]
    );
    let all = (0..out["n"].as_array().unwrap().len())
        .map(|i| at(&out, &json!(i)))
        .collect::<Vec<_>>();
    assert_eq!(
        all,
        [
            "crc@vendor/crc.c:5",
            "run@x.c:10",
            "run@x.c:40",
            "Parser.helper@x.c:60"
        ]
    );
    // Calls to itself are left out; the same file comes first; the test's call still counts towards the in-degree.
    let run = 2;
    assert_eq!(
        names(&out, &out["c"][run]),
        ["Parser.helper@x.c:60", "crc@vendor/crc.c:5"]
    );
    assert_eq!(out["deg"][run], 1);
    assert_eq!(out["e"][run], 43);
    assert!(out.get("cut").is_none());
}

#[test]
fn past_the_budget_a_page_keeps_the_named_functions_and_their_nearest_neighbours() {
    let center = def("center", "src/a.c", 100);
    let mut defs = vec![center.clone()];
    let mut pairs = Vec::new();
    // Callers: one on the map (in another file, late in it), the rest not; callees: some in the same file.
    let mapped_caller = def("mapped", "src/z.c", 900);
    defs.push(mapped_caller.clone());
    pairs.push(call(&mapped_caller, &center));
    for i in 0..5 {
        let caller = def(&format!("caller{i}"), "src/b.c", 10 + i);
        pairs.push(call(&caller, &center));
        defs.push(caller);
        let callee = def(&format!("far{i}"), "src/c.c", 10 + i);
        pairs.push(call(&center, &callee));
        defs.push(callee);
    }
    let near_callee = def("near", "src/a.c", 300);
    pairs.push(call(&center, &near_callee));
    defs.push(near_callee);
    // A file a step names whole keeps as many of its functions as a file layer draws (twice a side).
    for line in 1..=6 {
        defs.push(def(&format!("whole{line}"), "src/w.c", line));
    }
    let doc = map(json!([
        {"id": "A1", "title": "first", "code": ["z.c:mapped"]},
        {"id": "A2", "title": "center", "code": ["a.c:center", "w.c"]},
    ]));
    let budget = DrillBudget {
        full_functions: 4,
        full_calls: 100,
        side: 2,
    };
    let out = offline_drill(&doc, "src", &defs, &pairs, &Fake(defs.clone()), &budget).unwrap();
    assert_eq!(out["mode"], "near");
    let kept = (0..out["n"].as_array().unwrap().len())
        .map(|i| at(&out, &json!(i)))
        .collect::<Vec<_>>();
    // The function on the map calls it first, then by file and line; its own file's callee before the others.
    assert_eq!(
        kept,
        [
            "center@a.c:100",
            "near@a.c:300",
            "caller0@b.c:10",
            "far0@c.c:10",
            "whole1@w.c:1",
            "whole2@w.c:2",
            "whole3@w.c:3",
            "whole4@w.c:4",
            "mapped@z.c:900"
        ]
    );
    let center_at = 0;
    assert_eq!(out["cut"][center_at.to_string()], json!([4, 4]));
    assert_eq!(
        names(&out, &out["c"][center_at]),
        ["near@a.c:300", "far0@c.c:10"]
    );
    // A neighbour's other calls are counted too: `mapped` calls only `center`, which is here.
    assert!(out["cut"].get("8").is_none());

    // The same budget with more room on each side keeps everyone, and says nothing is cut for `center`.
    let wide = DrillBudget { side: 24, ..budget };
    let out = offline_drill(&doc, "src", &defs, &pairs, &Fake(defs.clone()), &wide).unwrap();
    assert_eq!(out["mode"], "near");
    assert!(out["cut"].get("0").is_none());
    assert_eq!(out["n"].as_array().unwrap().len(), defs.len());
}

#[test]
fn the_same_code_in_any_order_gives_the_same_page() {
    let defs: Vec<Function> = (0..40)
        .map(|i| def(&format!("f{i}"), &format!("src/m{}.c", i % 7), i))
        .collect();
    let pairs: Vec<(String, String)> = (0..40)
        .flat_map(|i| [(i, (i * 7 + 3) % 40), (i, (i + 1) % 40)])
        .map(|(a, b)| call(&defs[a], &defs[b]))
        .collect();
    let doc = map(json!([{"id": "A1", "title": "x", "code": ["m1.c:f1", "m2.c:f9"]}]));
    let budget = DrillBudget {
        full_functions: 10,
        ..DrillBudget::default()
    };
    let one = offline_drill(&doc, "src", &defs, &pairs, &Fake(defs.clone()), &budget).unwrap();
    let mut shuffled_defs = defs.clone();
    shuffled_defs.reverse();
    let mut shuffled_pairs = pairs.clone();
    shuffled_pairs.reverse();
    shuffled_pairs.extend(pairs.iter().take(5).cloned());
    let two = offline_drill(
        &doc,
        "src",
        &shuffled_defs,
        &shuffled_pairs,
        &Fake(shuffled_defs.clone()),
        &budget,
    )
    .unwrap();
    assert_eq!(one.to_string(), two.to_string());
    assert_eq!(one["mode"], "near");
}

#[test]
fn a_mid_sized_project_fits_a_page_and_names_no_absolute_path() {
    // 5,000 functions in 250 files and 25,000 calls: a few hundred source files' worth.
    let defs: Vec<Function> = (0..5_000u64)
        .map(|i| {
            let mut f = def(
                &format!("module_{}.handle_request_{i}", i % 250),
                &format!("src/pkg{}/module_{}.py", i % 25, i % 250),
                1 + (i / 250) * 30,
            );
            f.kind = if i % 3 == 0 { "method" } else { "function" }.into();
            f
        })
        .collect();
    let pairs: Vec<(String, String)> = (0..25_000usize)
        .map(|k| (k % 5_000, (k * 7919 + k / 5_000 * 13 + 1) % 5_000))
        .filter(|(a, b)| a != b)
        .map(|(a, b)| call(&defs[a], &defs[b]))
        .collect();
    let doc =
        map(json!([{"id": "A1", "title": "x", "code": ["pkg1/module_1.py:handle_request_1"]}]));
    let out = offline_drill(
        &doc,
        "src",
        &defs,
        &pairs,
        &Fake(defs.clone()),
        &DrillBudget::default(),
    )
    .unwrap();
    assert_eq!(out["mode"], "full");
    assert_eq!(out["n"].as_array().unwrap().len(), 5_000);
    let text = out.to_string();
    assert!(text.len() < 600_000, "{} bytes", text.len());
    for file in out["files"].as_array().unwrap() {
        let file = file.as_str().unwrap();
        assert!(
            !file.starts_with('/') && !file.contains(':') && !file.starts_with("src/"),
            "{file}"
        );
    }
}
