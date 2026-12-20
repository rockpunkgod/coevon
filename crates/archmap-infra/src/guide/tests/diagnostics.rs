use super::{json, sample, Value};

#[test]
fn fluent_diagnoses_broken_plural_rules_and_duplicates_without_cascading() {
    let original = "calls = { $outside ->\n   [one] One\n  *[other] Other\n}\nlabel = OK";
    let broken = original.replace("[one]", "wrong-place = inserted\n   [one]");
    let g = sample(&[
        ("i18n/en.ftl", &broken),
        ("i18n/es.ftl", original),
        ("i18n/fr.ftl", "label = Un\nlabel = Deux"),
    ]);
    let d = &g["diagnostics"];
    assert_eq!(d["translationFiles"], 3);
    assert_eq!(d["review"], 0, "{d}");
    let issues = d["entries"].as_array().unwrap();
    assert!(
        issues.iter().any(|e| e["code"] == "invalidTranslation"
            && e["at"]["file"] == "shop/i18n/en.ftl"
            && e["at"]["line"] == 1),
        "{d}"
    );
    let duplicate = issues
        .iter()
        .find(|e| e["code"] == "duplicateTranslation")
        .unwrap();
    assert_eq!(duplicate["at"]["line"], 2);
    assert_eq!(duplicate["receiver"]["line"], 1);
    assert_eq!(d["errors"], issues.len());
    assert!(!d.to_string().contains("inserted"));
}

#[test]
fn fluent_compares_sibling_locales_in_a_three_letter_source_directory() {
    let g = sample(&[
        ("src/en.ftl", "ok = OK\ndone = Done"),
        ("src/zh-CN.ftl", "ok = OK"),
        ("app/en.ftl", "other = OK"),
    ]);
    let report = &g["diagnostics"];
    assert_eq!(report["review"], 1, "{report}");
    let issue = &report["entries"][0];
    assert_eq!(issue["code"], "missingTranslation");
    assert_eq!(issue["subject"], "done");
    assert_eq!(issue["at"]["file"], "shop/src/zh-CN.ftl");
}

#[test]
fn fluent_finds_keys_absent_from_the_largest_file_without_repeating_them() {
    let g = sample(&[
        ("en.ftl", "ok = OK\na = A\nb = B"),
        ("fr.ftl", "ok = OK\nback = Back"),
        ("es.ftl", "ok = OK\nback = Back"),
        ("ru.ftl", "ok = OK"),
    ]);
    let report = &g["diagnostics"];
    assert_eq!(report["review"], 8, "{report}");
    let mut files: Vec<_> = report["entries"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|entry| entry["subject"] == "back")
        .map(|entry| entry["at"]["file"].as_str().unwrap())
        .collect();
    files.sort_unstable();
    assert_eq!(files, ["shop/en.ftl", "shop/ru.ftl"]);
}

#[test]
fn fluent_compares_variables_in_patterns_and_attributes_only_between_peer_locales() {
    let g = sample(&[
        (
            "i18n/en/app.ftl",
            "hello = Hello { $name }\n    .title = { NUMBER($count) }\nok = OK",
        ),
        (
            "i18n/fr/app.ftl",
            "hello = Bonjour { $name }\n    .title = { NUMBER($total) }",
        ),
        ("i18n/fr/news.ftl", "different = OK"),
        ("other/en.ftl", "only-here = OK"),
        ("other/fr.ftl", "only-here = OK"),
    ]);
    let d = &g["diagnostics"];
    assert_eq!(d["errors"], 0, "{d}");
    assert_eq!(d["translationMessages"], 6);
    assert_eq!(d["review"], 2, "{d}");
    let entries = d["entries"].as_array().unwrap();
    let vars = entries
        .iter()
        .find(|e| e["code"] == "translationVariables")
        .unwrap();
    assert_eq!(vars["missing"], json!(["count"]));
    assert_eq!(vars["extra"], json!(["total"]));
    let missing = entries
        .iter()
        .find(|e| e["code"] == "missingTranslation")
        .unwrap();
    assert_eq!(missing["subject"], "ok");
    assert_eq!(missing["receiver"]["line"], 3);
    assert_eq!(missing["at"]["file"], "shop/i18n/fr/app.ftl");
    assert!(!d.to_string().contains("Bonjour"));
}

const SENDER: &str = r#"
class Wire {
    static JsonSerializerOptions Json = new() { PropertyNamingPolicy = JsonNamingPolicy.CamelCase };
    public void Send(string method, object parameters = null) {
        JsonSerializer.Serialize(new { id, method, @params = parameters ?? new { } }, Json);
    }
}
partial class Ui {
    public void Ask(string method, object args = null) => wire.Send(method, args);
    void Replace(string method, string[] keys) => Ask(method, new { keys });
}
"#;

const RECEIVER: &str = r#"
#[derive(Deserialize)]
#[serde(tag = "method", content = "params", rename_all = "camelCase", rename_all_fields = "camelCase")]
enum Call {
    Pay(Payment),
    ReplaceItems { keys: Vec<String>, #[serde(default)] dry_run: bool },
    #[serde(rename="clearCart")]
    Reset {},
    #[serde(rename_all="camelCase")]
    Login { user_id: String, hint: Option<String>, #[serde(default)] remember: bool },
}
fn run(req: Call) {
    match req {
        Call::Pay(data) => pay(data),
        _ => {}
    }
}"#;

const PAYMENT: &str = r#"
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Payment {
    pub order_id: String,
    #[serde(rename = "amount")]
    pub cents: usize,
    pub url_value: Option<String>,
    #[serde(skip)]
    pub cached: bool,
}"#;

fn check(body: &str) -> Value {
    let ui = format!("partial class Ui {{ void Buy() {{\n{body}\n}} }}");
    sample(&[
        ("Wire.cs", SENDER),
        ("Ui.cs", &ui),
        ("call.rs", RECEIVER),
        ("payment.rs", PAYMENT),
    ])
}

#[test]
fn message_checks_use_real_hosts_and_never_emit_values_or_guessed_links() {
    let g = check(
        r#"shell.Ask("pay", new { cart.OrderId, amount = 30, URLValue = "not-in-report" });
        Ask("pay", new { amount = 0, nested = new { orderId = "not-in-report" } });
        wire.Send("pay", new { orderId, amount, typo = "not-in-report" });
        Ask("login", new { userId, stale = true });
        Ask("logIn", new { userId });
        // Ask("hidden", new { ignore });
        Replace("replaceItems", keys);
        text.Replace("ignored", "also ignored");"#,
    );
    let d = &g["diagnostics"];
    assert_eq!(d["passed"], 2, "{d}");
    assert_eq!(d["errors"], 3, "{d}");
    assert_eq!(d["review"], 1);
    assert_eq!(d["receiverMethods"], 4);
    assert_eq!(d["observedMethods"], 3);
    assert_eq!(d["unobserved"][0]["subject"], "clearCart");
    assert_eq!(d["unobserved"][0]["at"]["file"], "shop/call.rs");
    let entries = d["entries"].as_array().unwrap();
    assert_eq!(entries[0]["code"], "missingFields");
    assert_eq!(entries[0]["missing"], json!(["orderId"]));
    assert_eq!(entries[0]["extra"], json!(["nested"]));
    assert_eq!(entries[1]["code"], "rejectedFields");
    assert_eq!(entries[1]["extra"], json!(["typo"]));
    assert_eq!(entries[2]["code"], "unknownMethod");
    assert_eq!(entries[3]["code"], "extraFields");
    let pay = &entries[4];
    assert_eq!(pay["at"], json!({"file":"shop/Ui.cs","line":2}));
    assert_eq!(pay["receiver"], json!({"file":"shop/call.rs","line":5}));
    assert_eq!(pay["schema"], json!({"file":"shop/payment.rs","line":4}));
    assert_eq!(pay["handler"], json!({"file":"shop/call.rs","line":14}));
    assert_eq!(pay["caller"], "Buy");
    assert_eq!(g["links"].as_array().unwrap().len(), 2);
    assert_eq!(g["groups"][3]["affected"], json!([1]));
    assert!(!g.to_string().contains("not-in-report"));
}

#[test]
fn literal_conflicts_include_only_json_kinds_and_do_not_mark_unknown_values_as_errors() {
    let g = check(
        r#"Ask("pay", new { orderId, amount="not-in-report" });
        Ask("login", new { userId, remember="not-in-report" });
        Ask("pay", new { orderId, amount=0, urlValue=(string?)null });
        Ask("login", new { userId, remember=(bool?)null });
        Ask("pay", new { orderId, amount=someVariable });
        Ask("pay", flag ? new { orderId, amount=1 } : new { orderId, amount=false });"#,
    );
    let d = &g["diagnostics"];
    assert_eq!(d["errors"], 3, "{d}");
    assert_eq!(d["passed"], 2);
    assert_eq!(d["review"], 1);
    assert_eq!(
        d["entries"][0]["types"],
        json!([{"field":"amount","expected":"number","actual":"text"}])
    );
    assert_eq!(d["entries"][2]["types"][0]["actual"], "null");
    assert_eq!(d["entries"][3]["code"], "conditionalFields");
    assert!(!d.to_string().contains("not-in-report"));

    let converted = PAYMENT.replace(
        "pub cents: usize",
        "#[serde(deserialize_with=\"as_number\")] pub cents: usize",
    );
    let g = sample(&[
        ("Wire.cs", SENDER),
        ("call.rs", RECEIVER),
        ("payment.rs", &converted),
        (
            "Ui.cs",
            r#"partial class Ui { void Buy(){ Ask("pay", new { orderId, amount="converted" }); } }"#,
        ),
    ]);
    assert_eq!(g["diagnostics"]["errors"], 0);
    assert_eq!(g["diagnostics"]["passed"], 1);
}

#[test]
fn conditionals_and_unknown_values_never_mask_a_missing_key() {
    let g = check(
        r#"var both = ok ? (object)new { userId, remember = true } : new { userId };
        Ask("login", both);
        var one = ok ? new { userId } : new { hint };
        Ask("login", one);
        var changed = new { userId };
        changed = somethingElse;
        Ask("login", changed);
        Ask(name, input);
        Ask(undo ? "clearCart" : "doNotExist");"#,
    );
    let d = &g["diagnostics"];
    assert_eq!(d["passed"], 2, "{d}");
    assert_eq!(d["errors"], 1);
    assert_eq!(d["review"], 3);
    assert_eq!(d["entries"][0]["subject"], "doNotExist");
    assert_eq!(d["entries"][1]["code"], "conditionalFields");
    assert_eq!(d["entries"][1]["missing"], json!(["userId"]));
    assert_eq!(d["entries"][2]["code"], "unverified");
    assert_eq!(d["entries"][3]["subject"], "");
}

#[test]
fn draft_evidence_recovers_local_callers_without_adding_write_access() {
    use super::{fs, overview, remember, trial_scope, BTreeSet, Workspace};
    let dir = tempfile::tempdir().unwrap();
    let repo = dunce::canonicalize(dir.path()).unwrap();
    let ws = Workspace {
        repo: repo.clone(),
        source: repo.clone(),
    };
    fs::write(repo.join("Wire.cs"), SENDER).unwrap();
    fs::write(repo.join("call.rs"), RECEIVER).unwrap();
    fs::write(repo.join("en.ftl"), "pay = Pay\n").unwrap();
    crate::git::run(&repo, &["init", "-q"]).unwrap();
    crate::git::run(&repo, &["add", "Wire.cs", "call.rs", "en.ftl"]).unwrap();
    fs::write(repo.join("payment.rs"), PAYMENT).unwrap();
    fs::write(
        repo.join("Local.cs"),
        r#"partial class Ui { void Buy() { Ask("pay", new { amount=2 }); } }"#,
    )
    .unwrap();
    let mut map = json!({"draft":{"by":"code"},"stages":[{"id":"A","nodes":[
        {"id":"A1","title":"Trial","code":["Wire.cs"]}]}]});
    let files = ["call.rs", "Wire.cs", "Local.cs", "payment.rs", "en.ftl"].map(String::from);
    remember(&mut map, &BTreeSet::from(files), &repo, &repo);
    assert_eq!(
        map["guideSources"]["files"],
        json!(["Local.cs", "en.ftl", "payment.rs"])
    );
    map.as_object_mut().unwrap().remove("draft");
    fs::write(
        repo.join("Later.cs"),
        r#"partial class Ui { void Later() { Ask("unrelated"); } }"#,
    )
    .unwrap();
    let doc = serde_json::from_value(map).unwrap();
    let v = overview(&doc, &ws).unwrap();
    assert_eq!(v["diagnostics"]["translationFiles"], 1);
    assert_eq!(v["diagnostics"]["errors"], 1);
    let check = &v["diagnostics"]["entries"][0];
    assert_eq!(check["at"]["file"], "Local.cs");
    assert_eq!(check["schema"]["file"], "payment.rs");
    assert_eq!(check["missing"], json!(["orderId"]));
    assert_eq!(
        trial_scope(&doc, &ws, &["stage:A".into()]).unwrap().1,
        BTreeSet::from(["Wire.cs".into()])
    );
    assert!(!v.to_string().contains("Later.cs"));
}

#[test]
fn ambiguous_senders_receivers_or_payloads_are_not_matches() {
    for (extra, text, code) in [
        ("another.cs", SENDER, "ambiguousSender"),
        ("another.rs", RECEIVER, "ambiguousServer"),
        ("another.rs", PAYMENT, "unverified"),
    ] {
        let g = sample(&[
            ("Wire.cs", SENDER),
            ("call.rs", RECEIVER),
            ("payment.rs", PAYMENT),
            (extra, text),
            (
                "Ui.cs",
                r#"class U { void Pay() { wire.Send("pay", new { orderId, amount }); } }"#,
            ),
        ]);
        let d = &g["diagnostics"];
        assert_eq!(d["passed"], 0, "{d}");
        assert_eq!(d["review"], 1);
        assert_eq!(d["entries"][0]["code"], code);
        assert_eq!(g["links"], json!([]));
    }
}

#[test]
fn missing_envelope_keys_do_not_make_an_entire_check_disappear() {
    let ui = r#"partial class Ui { void Try() { Ask("login", new { UserId = "4" }); } }"#;
    let report = |sender: &str| {
        sample(&[("Wire.cs", sender), ("Ui.cs", ui), ("call.rs", RECEIVER)])["diagnostics"].take()
    };
    let named = SENDER.replace("id, method, @params", "Id = id, Method = method, Params");
    let good = report(&named);
    assert_eq!(good["passed"], 1, "{good}");
    assert_eq!(good["review"], 0);
    for bad in [
        named.replace(", Json);", ");"),
        SENDER.replace("method, @params", "action = method, payload"),
    ] {
        let d = report(&bad);
        assert_eq!(d["passed"], 0, "{d}");
        assert_eq!(d["review"], 1);
        assert_eq!(d["entries"][0]["code"], "requestEnvelope");
        assert_eq!(d["entries"][0]["missing"], json!(["method", "params"]));
        assert_eq!(d["entries"][0]["receiver"]["file"], "shop/call.rs");
    }
    let d = report("class Wire { }");
    assert_eq!(d["entries"][0]["code"], "noSender");
    assert_eq!(d["entries"][0]["at"]["file"], "shop/call.rs");
    let notification = SENDER.replace("id, method,", "method,");
    assert_eq!(report(&notification)["review"], 0);
    let opaque = named.replace(", Json);", ", Options());");
    let clash = SENDER.replace("id, method,", "id, Method = method, method,");
    for sender in [opaque, clash] {
        let d = report(&sender);
        assert_eq!(d["passed"], 0, "{d}");
        assert_eq!(d["entries"][0]["code"], "unverified");
    }
}

#[test]
fn checks_follow_the_actual_options_owner_and_payload_of_serialize() {
    let buy = r#"partial class Ui { void Try() { Ask("login", new { UserId = "4" }); } }
        class Prompt { void Ask(string name,int answer) {} void Try() { Ask("question", 1); this.Ask("again", 2); } }
    "#;
    let wrong_type = buy.replace(r#"UserId = "4""#, "UserId = 4");
    let g = sample(&[
        ("Wire.cs", SENDER),
        ("Buy.cs", &wrong_type),
        ("call.rs", RECEIVER),
    ]);
    assert_eq!(g["diagnostics"]["entries"][0]["code"], "typeMismatch");
    assert_eq!(
        g["diagnostics"]["entries"][0]["types"][0]["field"],
        "userId"
    );
    for (sender, code) in [
        (SENDER.into(), "matched"),
        (SENDER.replace(", Json);", ");"), "missingFields"),
        (SENDER.replace(", Json);", ", Options());"), "unverified"),
        (
            SENDER.replace(
                "PropertyNamingPolicy =",
                "Converters = { new UserConverter() }, PropertyNamingPolicy =",
            ),
            "unverified",
        ),
        (
            SENDER.replace("parameters ?? new { }", "new { }"),
            "unverified",
        ),
        (
            SENDER.replace("id, method,", r#"id, method = "login","#),
            "unverified",
        ),
    ] {
        let g = sample(&[("Wire.cs", &sender), ("Buy.cs", buy), ("call.rs", RECEIVER)]);
        let entries = g["diagnostics"]["entries"].as_array().unwrap();
        assert_eq!(entries.len(), 1, "{entries:?}");
        assert_eq!(entries[0]["code"], code, "{entries:?}");
    }
}

#[test]
fn unsupported_rules_and_incomplete_files_cannot_certify_a_request() {
    let caller = r#"partial class Ui { void Try() { Ask("login", new { userId = 4 }); } }"#;
    for attr in [
        r#"#[serde(rename(deserialize="other"))]"#,
        "#[serde(flatten)]",
        "#[cfg(feature)]",
        r#"#[serde(alias="id")]"#,
    ] {
        let receiver = RECEIVER.replace("user_id:", &format!("{attr} user_id:"));
        let g = sample(&[
            ("client.cs", SENDER),
            ("caller.cs", caller),
            ("call.rs", &receiver),
        ]);
        assert_eq!(
            g["diagnostics"]["entries"][0]["code"], "unverified",
            "{attr}"
        );
        assert_eq!(g["diagnostics"]["errors"], 0);
    }
    let broken = format!("{caller}\nclass Incomplete {{ void Next(");
    let g = sample(&[
        ("client.cs", SENDER),
        ("caller.cs", &broken),
        ("call.rs", RECEIVER),
    ]);
    assert_eq!(g["diagnostics"]["passed"], 0);
    assert_eq!(g["diagnostics"]["entries"][0]["code"], "skippedFile");
    assert_eq!(g["diagnostics"]["truncated"], true);
}

#[test]
fn broken_web_links_are_located_without_exporting_query_data() {
    let g = sample(&[
        (
            "app/page.tsx",
            "import Pay from './missing'\nexport default function Page(){return <Pay/>}",
        ),
        (
            "api.js",
            "fetch('/unmatched?name=not-in-report');\nfetch('/ok');",
        ),
        ("orders.py", "@app.get('/ok')\ndef order(): pass"),
    ]);
    let d = &g["diagnostics"];
    assert_eq!(d["matchedHttp"], 1);
    assert_eq!(d["review"], 2);
    assert_eq!(d["entries"][0]["code"], "unresolvedImport");
    assert_eq!(
        d["entries"][0]["at"],
        json!({"file":"shop/app/page.tsx","line":2})
    );
    assert_eq!(d["entries"][1]["code"], "unmatchedRequest");
    assert_eq!(d["entries"][1]["subject"], "GET /unmatched");
    assert!(!g.to_string().contains("not-in-report"));
}
