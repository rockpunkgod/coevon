use super::*;
use std::fs;

mod diagnostics;
mod trace;

fn sample(files: &[(&str, &str)]) -> Value {
    let d = tempfile::tempdir().unwrap();
    let repo = dunce::canonicalize(d.path()).unwrap();
    let source = repo.join("shop");
    let mut stages = vec![];
    for (i, (file, src)) in files.iter().enumerate() {
        let path = source.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, src).unwrap();
        stages.push(json!({"id":format!("s{i}"),"name":format!("part{i}"),"nodes":[
             {"id":format!("n{i}"),"title":"item","tests":["smoke"],"code":[format!("{file}:item")]}
        ]}));
    }
    let doc = serde_json::from_value(json!({"stages":stages})).unwrap();
    overview(&doc, &Workspace { repo, source }).unwrap()
}

#[test]
fn topic_suggestions_recognize_component_names_without_substring_matches() {
    for (name, expected) in [
        ("CheckoutForm", "checkout"),
        ("sendOrderEmail", "email"),
        ("AuthMiddleware", "login"),
        ("SignIn", "login"),
        ("Pay499", "payment"),
        ("Payload", ""),
        ("searchable", ""),
        ("退款", "refund"),
    ] {
        assert_eq!(topic(name), expected, "{name}");
    }
}

#[test]
fn automatic_steps_can_span_several_independently_locked_web_files() {
    let d = tempfile::tempdir().unwrap();
    let repo = dunce::canonicalize(d.path()).unwrap();
    fs::create_dir_all(repo.join("app/checkout")).unwrap();
    fs::write(
        repo.join("app/checkout/page.tsx"),
        "import Pay from '../../Pay'; export default function Page(){return <Pay/>}",
    )
    .unwrap();
    fs::write(
        repo.join("Pay.tsx"),
        "export default function Pay(){return fetch('/api/orders')}",
    )
    .unwrap();
    fs::write(
        repo.join("orders.py"),
        "@app.get('/api/orders')\ndef orders(): pass",
    )
    .unwrap();
    let ws = Workspace {
        source: repo.clone(),
        repo,
    };
    let doc = serde_json::from_value(json!({"draft":{"by":"code"},"stages":[
        {"id":"A","name":"checkout etc","nodes":[
            {"id":"A1","title":"Checkout","code":["app/checkout/page.tsx:Page","Pay.tsx:Pay"]},
            {"id":"A2","title":"Orders","code":["orders.py:orders"]}
        ]}
    ]}))
    .unwrap();
    let g = overview(&doc, &ws).unwrap();
    assert_eq!(g["groups"].as_array().unwrap().len(), 3);
    assert_eq!(g["groups"][2]["affected"], json!([0, 1]));
    assert_eq!(g["groups"][1]["topic"], "payment");
    let (ids, files) = trial_scope(&doc, &ws, &["file:Pay.tsx".into()]).unwrap();
    assert_eq!(ids, ["A1"]);
    assert_eq!(files, BTreeSet::from(["Pay.tsx".to_owned()]));
    assert!(trial_scope(&doc, &ws, &["stage:A".into()]).is_err());
    let (ids, files) = trial_scope(
        &doc,
        &ws,
        &["file:Pay.tsx".into(), "file:app/checkout/page.tsx".into()],
    )
    .unwrap();
    assert_eq!(ids, ["A1"]);
    assert_eq!(files.len(), 2);
    assert!(keep_web_groups(&doc));
    let mut reviewed = doc;
    reviewed.extra.remove("draft");
    reviewed
        .extra
        .insert("guideGrouping".into(), json!("web-files"));
    assert_eq!(overview(&reviewed, &ws).unwrap(), g);
    assert_eq!(
        trial_scope(&reviewed, &ws, &["file:Pay.tsx".into()])
            .unwrap()
            .1,
        BTreeSet::from(["Pay.tsx".to_owned()])
    );
}

#[test]
fn page_component_and_api_are_grounded_in_separate_files() {
    let g=sample(&[
        ("app/(public)/checkout/page.tsx","import Pay from '../../../components/Pay';\nexport default function Page(){return <Pay />;}"),
        ("components/Pay.tsx","\nexport default function Pay(){\nreturn fetch('/api/orders?private=secret',{method:'POST'});\n}"),
        ("api.py","@router.post('/api/orders')\nasync def pay(): pass\n"),
    ]);
    assert_eq!(g["coverage"]["parsed"], 3);
    assert_eq!(g["groups"][0]["topic"], "checkout");
    assert_eq!(g["groups"][0]["routes"][0]["path"], "/checkout");
    assert_eq!(g["groups"][1]["files"][0], "shop/components/Pay.tsx");
    assert_eq!(g["links"].as_array().unwrap().len(), 2);
    assert_eq!(g["links"][0]["kind"], "component");
    assert_eq!(g["links"][0]["targetLine"], 2);
    assert_eq!(g["groups"][0]["routes"][0]["line"], 2);
    assert_eq!(g["links"][0]["line"], 2);
    assert_eq!(g["links"][1]["label"], "POST /api/orders");
    assert_eq!(g["links"][1]["targetFile"], "shop/api.py");
    assert_eq!(g["groups"][2]["affected"], json!([0, 1]));
    assert!(!g.to_string().contains("secret"));
}

#[test]
fn typed_routes_match_by_method_and_shape_only() {
    let g = sample(&[
        (
            "src/app/api/orders/[id]/route.ts",
            "export async function GET(){return 200;}",
        ),
        (
            "client.js",
            "axios.get(`/api/orders/${id}`); axios.post('/api/orders/{}'); // fetch('/unrelated')",
        ),
        (
            "server.py",
            "@app.route('/refund', methods=['POST'])\ndef f(): pass\n",
        ),
        (
            "index.jsx",
            "const el=<Route path='/cart'/>; fetch('/refund',{method:'POST'});",
        ),
    ]);
    assert_eq!(g["links"].as_array().unwrap().len(), 2);
    assert_eq!(g["groups"][3]["topic"], "cart");
    assert_eq!(g["coverage"]["unmatched"], 1);
    assert_eq!(g["diagnostics"]["entries"][0]["code"], "methodMismatch");
    assert_eq!(g["diagnostics"]["entries"][0]["methods"], json!(["GET"]));
    assert_eq!(g["diagnostics"]["entries"][0]["candidates"][0]["line"], 1);
}

#[test]
fn duplicate_handlers_external_hosts_comments_and_dynamic_methods_are_not_edges() {
    let g=sample(&[
        ("a.js","app.get('/a', handler);"),
        ("b.ts","router.get('/a', handler);"),
        ("c.js","fetch('/a'); fetch('https://other.test/a'); fetch('/x',{method:verb}); const t=\"fetch('/x')\";"),
        ("d.py","@app.get('/x')\ndef f(): pass\n"),
    ]);
    assert_eq!(g["links"], json!([]));
    assert_eq!(g["coverage"]["unmatched"], 1);
    assert_eq!(g["groups"][2]["routes"].as_array().unwrap().len(), 1);
    let d = &g["diagnostics"];
    assert_eq!(d["review"], 2);
    assert_eq!(d["entries"][0]["code"], "dynamicRequest");
    assert_eq!(d["entries"][1]["code"], "ambiguousRequest");
    assert_eq!(
        d["entries"][1]["candidates"],
        json!([
            {"file":"shop/a.js","line":1},{"file":"shop/b.ts","line":1}
        ])
    );
}

#[test]
fn tracked_but_unmapped_pages_are_read_only_and_stay_within_the_source_root() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = dunce::canonicalize(tmp.path()).unwrap();
    let source = repo.join("web");
    fs::create_dir_all(source.join("app/orders")).unwrap();
    fs::write(
        source.join("app/orders/page.tsx"),
        "export default function Orders(){return fetch('/orders')}",
    )
    .unwrap();
    fs::write(
        source.join("handler.py"),
        "@app.get('/orders')\ndef orders(): pass\n",
    )
    .unwrap();
    fs::write(
        repo.join("other.py"),
        "@app.get('/orders')\ndef other(): pass\n",
    )
    .unwrap();
    crate::git::run(&repo, &["init", "-q"]).unwrap();
    crate::git::run(&repo, &["add", "."]).unwrap();
    fs::write(
        source.join("private.py"),
        "@app.get('/orders')\ndef private(): pass\n",
    )
    .unwrap();
    let ws = Workspace { repo, source };
    let doc = serde_json::from_value(json!({"draft":{"by":"code"},"stages":[{"id":"a","nodes":[
        {"id":"A1","title":"Orders","code":["handler.py:orders"]}]}]}))
    .unwrap();
    let view = overview(&doc, &ws).unwrap();
    assert_eq!(view["coverage"]["parsed"], 2);
    assert_eq!(view["groups"][1]["readOnlyFile"], "web/app/orders/page.tsx");
    assert_eq!(view["groups"][1]["files"], json!([]));
    assert_eq!(view["links"][0]["targetFile"], "web/handler.py");
    assert!(trial_scope(&doc, &ws, &["file:app/orders/page.tsx".to_owned()]).is_err());
    assert!(!view.to_string().contains("private"));
    // A concurrent manual edit must survive even if the client and host are
    // both still looking at the same older map.
    let path = ws.repo.join("map.json");
    fs::write(&path, b"{}").unwrap();
    let rev = crate::map_edit::revision(&path, b"{}").unwrap();
    let changed = br#"{"project":"Another","stages":[]}"#;
    fs::write(&path, changed).unwrap();
    assert!(add_feature(&doc, &ws, &path, &rev, "web/app/orders/page.tsx", "Orders").is_err());
    assert_eq!(fs::read(path).unwrap(), changed);
}

#[test]
fn drafts_keep_only_already_indexed_local_files_as_read_only_evidence() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = dunce::canonicalize(tmp.path()).unwrap();
    let source = repo.join("shop");
    fs::create_dir_all(source.join("app/pay")).unwrap();
    fs::write(source.join("api.py"), "@app.post('/pay')\ndef pay(): pass").unwrap();
    fs::write(
        source.join("app/pay/page.tsx"),
        "export default function Pay(){return fetch('/pay',{method:'POST'})}",
    )
    .unwrap();
    fs::write(
        repo.join("outside.py"),
        "@app.post('/pay')\ndef outside(): pass",
    )
    .unwrap();
    fs::write(source.join("private.ts"), "fetch('/private')").unwrap();
    let ws = Workspace { repo, source };
    let mut raw = json!({"schema":2,"project":"shop","root":"shop",
        "draft":{"by":"code","coverage":{"without_functions":["a.rs","broken.rs"],
            "unreadable":["broken.rs"],"unreached":["app/other.ts","../outside.py"]}},
        "stages":[{"id":"A","nodes":[{"id":"A1","title":"Pay","code":["api.py:pay"]}]}]});
    for git in [false, true] {
        if git {
            crate::git::run(&ws.repo, &["init", "-q"]).unwrap();
            crate::git::run(&ws.repo, &["add", "shop/api.py"]).unwrap();
        }
        raw.as_object_mut().unwrap().remove("guideSources");
        remember(
            &mut raw,
            &BTreeSet::from(["api.py".into(), "app/pay/page.tsx".into()]),
            &ws.source,
            &ws.repo,
        );
        assert_eq!(raw["guideSources"]["files"], json!(["app/pay/page.tsx"]));
        // A path injected into a saved map must not make the sibling above
        // the source directory a competing endpoint.
        raw["guideSources"]["files"]
            .as_array_mut()
            .unwrap()
            .push("../outside.py".into());
        let doc = serde_json::from_value(raw.clone()).unwrap();
        let view = overview(&doc, &ws).unwrap();
        assert_eq!(view["coverage"]["parsed"], 2);
        assert_eq!(view["diagnostics"]["matchedHttp"], 1);
        assert_eq!(view["diagnostics"]["draftGapCount"], 3);
        assert_eq!(view["diagnostics"]["draftGaps"][0]["code"], "notIndexed");
        assert_eq!(
            view["diagnostics"]["draftGaps"][1]["at"]["file"],
            "shop/a.rs"
        );
        let entry = &view["groups"][1];
        assert_eq!(entry["evidenceOnly"], true);
        assert_eq!(entry["readOnlyFile"], "shop/app/pay/page.tsx");
        assert_eq!(entry["files"], json!([]));
        assert!(trial_scope(&doc, &ws, &["file:app/pay/page.tsx".into()]).is_err());
        assert!(!view.to_string().contains("private"));
        assert!(!view.to_string().contains("outside.py"));
        let path = ws.repo.join("sample.json");
        let bytes = serde_json::to_vec(&raw).unwrap();
        fs::write(&path, &bytes).unwrap();
        let rev = crate::map_edit::revision(&path, &bytes).unwrap();
        assert!(add_feature(&doc, &ws, &path, &rev, "shop/app/pay/page.tsx", "Page").is_err());
        assert_eq!(fs::read(&path).unwrap(), bytes);
    }
}

#[test]
fn registered_routes_include_static_prefixes_and_never_guess_dynamic_ones() {
    let g=sample(&[
        ("orders.py","orders=APIRouter(prefix='/v1')\n@orders.get('/orders')\ndef get_orders(): pass\napp.include_router(orders,prefix='/api')\n"),
        ("shop.py","shop = Blueprint('store',__name__,url_prefix='/unused')\n@shop.route('/items')\ndef products(): pass\napp.register_blueprint(shop,url_prefix='/store')\n"),
        ("server.js","const payments = express.Router(); payments.post('/payments', pay); app.use('/api', payments);"),
        ("unknown.py","router=APIRouter(prefix=settings.api)\n@router.get('/login')\ndef signin(): pass\n"),
        ("client.ts","fetch('/api/v1/orders'); fetch('/store/items'); axios.post('/api/payments'); fetch('/orders'); fetch('/login');"),
    ]);
    assert_eq!(g["links"].as_array().unwrap().len(), 3);
    assert_eq!(g["coverage"]["unmatched"], 2);
    assert_eq!(g["groups"][0]["routes"][0]["path"], "/api/v1/orders");
    assert_eq!(g["groups"][3]["routes"], json!([]));
}

#[test]
fn imported_routers_keep_the_registration_and_handler_lines() {
    let g = sample(&[
        ("server/main.py", "from .routes.orders import router as orders\napp = FastAPI()\napp.include_router(orders, prefix='/api')"),
        ("server/routes/orders.py", "router = APIRouter(prefix='/v1')\n@router.get('/orders')\ndef read(): pass"),
        ("server/index.ts", "import pay from './payments';\napp.use('/api', pay)"),
        ("server/payments.ts", "const router = express.Router();\nrouter.post('/pay', pay);\nexport default router;"),
        ("web/checkout.ts", "fetch('/api/v1/orders');\naxios.post('/api/pay');\nfetch('/v1/orders');\naxios.post('/pay')"),
    ]);
    let links = g["links"].as_array().unwrap();
    let requests: Vec<_> = links.iter().filter(|l| l["kind"] == "http").collect();
    assert_eq!(requests.len(), 2, "{links:?}");
    assert_eq!(requests[0]["label"], "GET /api/v1/orders");
    assert_eq!(requests[1]["label"], "POST /api/pay");
    assert_eq!(requests[0]["targetLine"], 2);
    let mounts: Vec<_> = links.iter().filter(|l| l["kind"] == "mount").collect();
    assert_eq!(mounts.len(), 2);
    assert_eq!(mounts[0]["line"], 3);
    assert_eq!(mounts[0]["targetLine"], 1);
    assert_eq!(mounts[1]["line"], 2);
    assert_eq!(g["coverage"]["unmatched"], 2);
    assert!(g["groups"][0]["affected"]
        .as_array()
        .unwrap()
        .contains(&json!(4)));
}

#[test]
fn editing_a_route_does_not_affect_siblings_through_their_shared_registration() {
    let g = sample(&[
        ("api/main.py", "from .checkout import router as checkout\nfrom .refund import router as refunds\napp = FastAPI()\napp.include_router(checkout, prefix='/api')\napp.include_router(refunds, prefix='/api')"),
        ("api/checkout.py", "router = APIRouter()\n@router.get('/orders')\ndef orders(): pass"),
        ("api/refund.py", "router = APIRouter()\n@router.get('/refund')\ndef refund(): pass"),
        ("web/Pay.tsx", "export default function Pay(){ return fetch('/api/orders') }"),
        ("web/app/checkout/page.tsx", "import Pay from '../../Pay'; export default function Checkout(){return <Pay/>}"),
        ("web/app/refund/page.tsx", "export default function Refund(){return fetch('/api/refund')}"),
    ]);
    let groups = &g["groups"];
    assert_eq!(groups[1]["affected"], json!([3, 4]));
    assert_eq!(groups[2]["affected"], json!([5]));
    assert_eq!(groups[0]["affected"], json!([1, 2, 3, 4, 5]));
    assert_eq!(g["links"].as_array().unwrap().len(), 5);
}

#[test]
fn a_shared_component_can_reach_all_pages_but_dense_cycles_stay_bounded() {
    let link = |from, to| Link {
        from,
        to,
        kind: "component",
        label: String::new(),
        file: String::new(),
        line: 1,
        target_file: String::new(),
        target_line: 1,
    };
    let mut groups: Vec<_> = (0..501).map(|_| Feature::default()).collect();
    let links = (1..501).map(|i| link(i, 0)).collect();
    impacts(&mut groups, &links);
    assert_eq!(groups[0].affected, (1..501).collect::<Vec<_>>());
    assert!(groups.iter().all(|g| !g.affected_limited));
    assert!(groups[1..].iter().all(|g| g.affected.is_empty()));

    let cycle = |n| (0..n).map(|i| link((i + 1) % n, i)).collect();
    impacts(&mut groups[..251], &cycle(251));
    assert!(groups[..251]
        .iter()
        .all(|g| g.affected.len() == 250 && !g.affected_limited));
    impacts(&mut groups, &cycle(501));
    assert!(groups
        .iter()
        .all(|g| g.affected.len() == 250 && g.affected_limited));
    assert_eq!(groups[500].affected, (0..250).collect::<Vec<_>>());
}

#[test]
fn nested_mounts_resolve_each_prefix_and_stop_on_cycles() {
    let g = sample(&[
        ("api/main.py", "from . import v1\napp = FastAPI()\napp.include_router(v1.root, prefix='/api')"),
        ("api/v1.py", "from .orders import routes\nroot = APIRouter(prefix='/v1')\nroot.include_router(routes, prefix='/user')"),
        ("api/orders.py", "routes = APIRouter(prefix='/orders')\n@routes.get('/history')\ndef read(): pass"),
        ("cycle.py", "first = APIRouter()\nsecond = APIRouter()\nfirst.include_router(second)\nsecond.include_router(first)\n@second.get('/loop')\ndef loop(): pass"),
        ("client.ts", "fetch('/api/v1/user/orders/history'); fetch('/user/orders/history'); fetch('/loop')"),
    ]);
    assert_eq!(
        g["groups"][2]["routes"][0]["path"],
        "/api/v1/user/orders/history"
    );
    assert_eq!(g["groups"][3]["routes"], json!([]));
    assert_eq!(g["groups"][0]["affected"], json!([1, 2, 4]));
    assert_eq!(g["groups"][1]["affected"], json!([2, 4]));
    assert_eq!(g["groups"][2]["affected"], json!([4]));
    assert_eq!(g["coverage"]["unmatched"], 2);
    assert_eq!(g["coverage"]["limited"], true);
}

#[test]
fn dynamic_and_double_mounts_do_not_invent_root_routes() {
    let g = sample(&[
        ("api/main.py", "from api.orders import router\napp.include_router(router, prefix=settings.base)"),
        ("api/orders.py", "router = APIRouter()\n@router.get('/orders')\ndef orders(): pass"),
        ("app.js", "import {router as basket} from './basket'; app.use('/v1', basket); app.use('/v2', basket);"),
        ("basket.js", "export const router = express.Router();\nrouter.get('/cart', cart)"),
        ("client.js", "fetch('/orders'); fetch('/cart'); fetch('/v1/cart'); fetch('/v2/cart')"),
    ]);
    assert!(
        !g["links"]
            .as_array()
            .unwrap()
            .iter()
            .any(|l| l["kind"] == "http"),
        "{g}"
    );
    assert_eq!(g["groups"][1]["routes"], json!([]));
    assert_eq!(g["groups"][3]["routes"], json!([]));
    assert!(g["coverage"]["unmatched"].as_u64().unwrap() >= 4);
}

#[test]
fn jsx_uses_the_actual_export_including_named_aliases() {
    let g=sample(&[
        ("index.jsx","import { Buy as Pay } from './buttons'; import Wrong from './buttons'; const c=<><Pay/><Wrong/></>;"),
        ("buttons.jsx","// header\n\nexport const Buy = () => <button/>;"),
    ]);
    assert_eq!(g["coverage"]["unmatched"], 1);
    assert_eq!(g["links"].as_array().unwrap().len(), 1);
    assert_eq!(g["links"][0]["targetLine"], 3);
    assert_eq!(g["links"][0]["label"], "Pay");
}

#[test]
fn lexical_bindings_hide_imports_and_fetch_only_in_their_own_scope() {
    let g = sample(&[
        (
            "app.tsx",
            r#"import View, { buy } from './store';
function Local(View: any, {send: buy}: any, fetch: any) { buy(); fetch('/order'); return <View/>; }
const slot = (View: any) => <View/>;
{ const buy = () => 3; buy() }
function run(){ if (true) { var buy = other; } buy() }
const ok = <View/>;
buy();
fetch('/order');"#,
        ),
        (
            "store.tsx",
            "export const buy = () => true; export default function Card(){return null}",
        ),
        ("api.py", "@app.get('/order')\ndef handle(): pass"),
    ]);
    let rows = g["links"].as_array().unwrap();
    let lines: BTreeSet<_> = rows.iter().map(|l| l["line"].as_u64().unwrap()).collect();
    assert_eq!(lines, BTreeSet::from([6, 7, 8]), "{rows:?}");
    assert_eq!(rows.len(), 3);
}

#[test]
fn next_pages_index_and_imports_below_a_function_are_still_discoverable() {
    let g = sample(&[
        (
            "src/pages/api/orders/index.ts",
            "export default function handle(req, res) { res.end() }",
        ),
        (
            "src/pages/cart.tsx",
            "export default function Cart() { return orders() }\nimport {orders} from '../api';",
        ),
        (
            "src/api.ts",
            "export function orders() { return fetch('/api/orders') }",
        ),
    ]);
    assert_eq!(g["groups"][0]["routes"][0]["path"], "/api/orders");
    assert_eq!(g["groups"][0]["routes"][0]["method"], "");
    // A default export alone tells us nothing about the HTTP method.
    assert_eq!(g["links"].as_array().unwrap().len(), 1);
    assert_eq!(g["links"][0]["kind"], "call");
    assert_eq!(g["coverage"]["unmatched"], 1);
}

#[test]
fn next_aliases_reach_a_service_and_handler_only_through_actual_uses() {
    let g = sample(&[
        ("web/tsconfig.json", r#"{
            // A typical Next.js project
            "compilerOptions": {"baseUrl":".", "paths":{"@/*":["./src/*"], "@/lib/*":["./services/*"],},},
        }"#),
        ("web/src/app/cart/page.tsx", "import Buy from '@/ui/Pay';\nexport default function Cart(){return <Buy/>}"),
        ("web/src/ui/Pay.tsx", "import {submit as send, unused} from '@/lib/orders';\nexport default function Buy(){return send()}"),
        ("web/services/orders.ts", "export function submit(){return fetch('/api/orders')}\nexport function unused(){}"),
        ("api.py", "@app.get('/api/orders')\ndef list_orders(): pass"),
    ]);
    let links = g["links"].as_array().unwrap();
    assert_eq!(links.len(), 3, "{links:?}");
    assert_eq!(links[0]["kind"], "component");
    assert_eq!(links[1]["kind"], "call");
    assert_eq!(links[1]["label"], "send");
    assert_eq!(links[1]["line"], 2);
    assert_eq!(links[1]["targetLine"], 1);
    assert_eq!(links[2]["kind"], "http");
    assert_eq!(g["groups"][4]["affected"], json!([1, 2, 3]));
}

#[test]
fn named_reexports_are_traced_by_symbol_without_joining_unrelated_pages() {
    let g = sample(&[
        ("app/checkout/page.tsx", "import { Submit as Buy } from '../../ui'\nexport default function Checkout(){return <Buy/>}"),
        ("app/refund/page.tsx", "import { Refund } from '../../ui'\nexport default function RefundPage(){return <Refund/>}"),
        ("ui/index.ts", "export {default as Refund} from './Refund'\nexport {Pay as Submit} from './actions'"),
        ("ui/actions.ts", "import Button from './Pay'\nexport {Button as Pay}"),
        ("ui/Pay.tsx", "// the real button\nexport default function Pay() {return fetch('/orders')}"),
        ("ui/Refund.tsx", "export default function Refund(){return null}"),
        ("api.py", "@app.get('/orders')\ndef orders(): pass"),
    ]);
    let links = g["links"].as_array().unwrap();
    let buy = links
        .iter()
        .find(|l| l["kind"] == "component" && l["from"] == 0)
        .unwrap();
    assert_eq!(buy["targetFile"], "shop/ui/Pay.tsx");
    assert_eq!(buy["line"], 2);
    assert_eq!(buy["targetLine"], 2);
    assert!(links.iter().any(|l| l["kind"] == "reexport"
        && l["from"] == 0
        && l["to"] == 2
        && l["targetLine"] == 2));
    assert_eq!(g["groups"][2]["affected"], json!([0, 1]));
    assert_eq!(g["groups"][3]["affected"], json!([0]));
    assert_eq!(g["groups"][6]["affected"], json!([0, 4]));
    assert_eq!(g["groups"][5]["affected"], json!([1]));
    assert_eq!(g["coverage"]["unmatched"], 0);
}

#[test]
fn type_only_cyclic_and_missing_reexports_create_no_calls() {
    let g = sample(&[
        ("client.ts", "import {a, b, c, d} from './index'; a(); b(); c(); d()"),
        ("index.ts", "export {a} from './next'\nexport type {b} from './next'\nexport {type c} from './next'\nexport {d} from './missing'"),
        ("next.ts", "export {a} from './index'; export type b = string; export interface c {}"),
    ]);
    assert_eq!(g["links"], json!([]));
    assert_eq!(g["coverage"]["unmatched"], 4);
}

#[test]
fn unresolved_aliases_never_guess_a_matching_file_or_use_ancestor_defaults() {
    let g = sample(&[
        (
            "tsconfig.json",
            r#"{"compilerOptions":{"paths":{"@/*":["src/*"]}}}"#,
        ),
        ("src/Login.tsx", "export default function Login(){}"),
        (
            "a/jsconfig.json",
            r#"{"compilerOptions":{"paths":{"@/*":["../src/*","../other/*"]}}}"#,
        ),
        (
            "b/tsconfig.json",
            r#"{"compilerOptions":{"paths":{"@/*":["../../src/*"]}}}"#,
        ),
        ("c/tsconfig.json", "invalid"),
        (
            "a/page.tsx",
            "import Login from '@/Login'; const el = <Login/>",
        ),
        (
            "b/page.tsx",
            "import Login from '@/Login'; const el = <Login/>",
        ),
        (
            "c/page.tsx",
            "import Login from '@/Login'; const el = <Login/>",
        ),
        (
            "d/page.tsx",
            "import Login from 'external'; const el = <Login/>",
        ),
    ]);
    assert_eq!(g["links"], json!([]));
    assert_eq!(g["coverage"]["unmatched"], 3);
}

#[test]
fn shared_files_are_declared_and_invalid_sources_are_not_read() {
    let d = tempfile::tempdir().unwrap();
    let repo = dunce::canonicalize(d.path()).unwrap();
    let doc=serde_json::from_value(json!({"stages":[
        {"id":"a","name":"orders","nodes":[{"id":"a1","title":"A","code":["x.py:a","../secret.py:other"]}]},
        {"id":"b","nodes":[{"id":"b1","title":"B","code":["x.py:b"]}]}
    ]})).unwrap();
    let g = overview(
        &doc,
        &Workspace {
            source: repo.clone(),
            repo,
        },
    )
    .unwrap();
    assert_eq!(g["groups"][0]["files"], json!(["x.py"]));
    assert_eq!(g["groups"][0]["shared"], json!([1]));
    assert_eq!(g["groups"][1]["shared"], json!([0]));
    assert_eq!(g["coverage"]["skipped"], 1);
    assert_eq!(g["diagnostics"]["entries"][0]["code"], "skippedFile");
}
