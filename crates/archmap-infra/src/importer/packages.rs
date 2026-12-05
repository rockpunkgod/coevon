use super::*;
fn notable(name: &str, source: &str) -> Option<Value> {
    let row = CATALOG["notable"].get(name)?;
    let terms = if source == "package.json" {
        json!({"match":[name.rsplit('/').next().unwrap_or(name)]})
    } else {
        json!({})
    };
    Some(module(
        &format!("dep-{name}"),
        name,
        val(&row[0]),
        val(&row[1]),
        source,
        terms,
    ))
}
pub(super) fn run(path: &Path, root: &Path, k: Kind) -> Result<Value> {
    match k {
        Kind::Python => python(path),
        Kind::Node => node(path, root),
        Kind::Compose => compose(path),
        Kind::Tree => tree(path, root),
        _ => unreachable!(),
    }
}
fn node(path: &Path, root: &Path) -> Result<Value> {
    let d = read_json(path)?;
    let base = path.parent().unwrap();
    let bins = if d["bin"].is_string() {
        let name = d["name"].as_str().unwrap_or("cli");
        json!({(name):d["bin"]})
    } else {
        d["bin"].clone()
    };
    let mut mods = vec![];
    for (name, file) in obj(&bins) {
        mods.push(module(
            &format!("bin-{name}"),
            &format!("命令 {name}"),
            "命令行入口",
            "对外接口",
            "package.json",
            json!({"code":child(base,val(file),root,true)?}),
        ));
    }
    if !empty(&d["scripts"]) {
        let config: Object = obj(&d["scripts"])
            .map(|(k, v)| (k.clone(), trim(val(v), 80).into()))
            .collect();
        mods.push(module(
            "npm-scripts",
            "npm 脚本",
            "脚本",
            "开发流程",
            "package.json",
            json!({"config":config}),
        ));
    }
    let mut deps = d["dependencies"].as_object().cloned().unwrap_or_default();
    deps.extend(obj(&d["devDependencies"]).map(|(k, v)| (k.to_owned(), v.clone())));
    for dep in deps.keys() {
        if let Some(m) = notable(dep, "package.json") {
            mods.push(m)
        }
    }
    let hints = if deps.contains_key("electron") {
        names(&[
            "Electron：执行线建议主进程、渲染进程、预加载脚本；交接物是 ipcMain / ipcRenderer 通道",
        ])
    } else {
        vec![]
    };
    Ok(report(
        format!("Node 包 {}", val(&d["name"])),
        mods,
        hints,
        vec![],
    ))
}
fn python(path: &Path) -> Result<Value> {
    let data: toml::Value = match toml::from_str(&text(path)?) {
        Ok(v) => v,
        Err(e) => {
            return Ok(report(
                "pyproject.toml".into(),
                vec![],
                vec![format!("TOML 配置无法解析：{e}")],
                vec![],
            ))
        }
    };
    let d = serde_json::to_value(data).map_err(|e| e.to_string())?;
    let project = &d["project"];
    let mut mods = vec![];
    for (name, target) in obj(&project["scripts"]) {
        let target = val(target);
        mods.push(module(
            &format!("cli-{name}"),
            &format!("命令 {name}"),
            "命令行入口",
            "对外接口",
            "pyproject",
            json!({"config":{"入口":target},"match":[target.rsplit(':').next().unwrap_or(target)]}),
        ));
    }
    for (group, entries) in obj(&project["entry-points"]) {
        for (name, v) in obj(entries) {
            let t = val(v);
            mods.push(module(&format!("ep-{group}-{name}"),&format!("{group} · {name}"),"插件入口点","宿主扩展点","pyproject",json!({"config":{"入口":t,"挂到":group},"match":[t.rsplit(':').next().unwrap_or(t)]})));
        }
    }
    for dep in strings(&project["dependencies"]) {
        let name = dep
            .split(['<', '>', '=', '!', '~', '[', ';', ' '])
            .next()
            .unwrap_or("")
            .to_lowercase();
        if let Some(m) = notable(&name, "pyproject") {
            mods.push(m)
        }
    }
    Ok(report(
        format!("Python 项目 {}", val(&project["name"])),
        mods,
        vec![],
        vec![],
    ))
}
fn tree(path: &Path, root: &Path) -> Result<Value> {
    static COMMENT: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?s)/\*.*?\*/|//[^\n]*").unwrap());
    static NODE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?:^|\n)\s*(?:&(\w+)|(\w+)\s*:\s*([\w,-]+)(?:@([0-9a-fA-F]+))?)\s*\{").unwrap()
    });
    static PROP: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?m)^\s*([\w,#-]+)\s*=\s*([^;]+);").unwrap());
    let code = text(path)?;
    let source = COMMENT.replace_all(&code, "");
    let mut mods = vec![];
    let rel = relative(path, root)?;
    for node in NODE.captures_iter(&source) {
        let start = node.get(0).unwrap().end();
        let tail = &source[start..];
        let mut depth = 1;
        let len = tail
            .char_indices()
            .find_map(|(i, c)| {
                depth += match c {
                    '{' => 1,
                    '}' => -1,
                    _ => 0,
                };
                (depth == 0).then_some(i)
            })
            .unwrap_or(tail.len());
        let props: Object = PROP
            .captures_iter(&tail[..len])
            .map(|p| {
                (
                    p[1].into(),
                    trim(&p[2].split_whitespace().collect::<Vec<_>>().join(" "), 80).into(),
                )
            })
            .collect();
        if props.is_empty() {
            continue;
        }
        let label = node.get(1).or_else(|| node.get(2)).unwrap().as_str();
        let compat = props
            .get("compatible")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim_matches('"');
        let kind = if compat.is_empty() {
            node.get(3).map_or("设备树节点", |v| v.as_str())
        } else {
            compat
        };
        mods.push(module(
            &format!("dt-{label}"),
            label,
            kind,
            "外设",
            "devicetree",
            json!({"config":props,"match":[label],"code":[rel]}),
        ));
    }
    Ok(report(
        format!(
            "设备树 {}：{} 个节点",
            path.file_name().unwrap_or_default().to_string_lossy(),
            mods.len()
        ),
        mods,
        vec![],
        vec![],
    ))
}
fn python_str(v: &Value, nested: bool) -> String {
    match v {
        Value::String(s) if nested => format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'")),
        Value::String(s) => s.into(),
        Value::Bool(b) => {
            if *b {
                "True".into()
            } else {
                "False".into()
            }
        }
        Value::Null => "None".into(),
        Value::Array(a) => format!(
            "[{}]",
            a.iter()
                .map(|x| python_str(x, true))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Value::Object(m) => format!(
            "{{{}}}",
            m.iter()
                .map(|(k, v)| format!(
                    "{}: {}",
                    python_str(&k.clone().into(), true),
                    python_str(v, true)
                ))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Value::Number(n) => n.to_string(),
    }
}
fn compose(path: &Path) -> Result<Value> {
    let input = text(path)?;
    let mut data: serde_yaml::Value =
        serde_yaml::from_str(&input).map_err(|e| format!("YAML 配置无法解析：{e}"))?;
    data.apply_merge().map_err(|e| e.to_string())?;
    let data = serde_json::to_value(data).map_err(|e| e.to_string())?;
    let mut mods = vec![];
    let mut lanes = vec![];
    for (name, svc) in obj(&data["services"]) {
        let config: Object = obj(svc)
            .filter(|(k, _)| {
                matches!(
                    k.as_str(),
                    "image" | "build" | "ports" | "command" | "environment"
                )
            })
            .map(|(k, v)| {
                let s = if let Some(a) = v.as_array() {
                    a.iter()
                        .map(|x| python_str(x, false))
                        .collect::<Vec<_>>()
                        .join(", ")
                } else {
                    python_str(v, false)
                };
                (k.clone(), trim(&s, 80).into())
            })
            .collect();
        let deps = &svc["depends_on"];
        let via = if deps.is_object() {
            obj(deps).map(|(k, _)| k.as_str()).collect()
        } else {
            strings(deps)
        }
        .into_iter()
        .map(|d| slug(&format!("svc-{d}")))
        .collect::<Vec<_>>();
        mods.push(module(
            &format!("svc-{name}"),
            name,
            "服务",
            "进程",
            "compose",
            json!({"config":config,"via":via}),
        ));
        lanes.push(name.to_owned());
    }
    Ok(report(
        format!("compose：{} 个服务", mods.len()),
        mods,
        names(&["每个服务通常是一条执行线"]),
        lanes,
    ))
}
