use super::*;
fn title<'a>(p: &'a Value, fallback: &'a str) -> &'a str {
    p.as_str().filter(|v| !v.is_empty()).unwrap_or(fallback)
}
pub(super) fn browser(path: &Path, root: &Path) -> Result<Value> {
    let d = read_json(path)?;
    let base = path.parent().unwrap();
    let bg = &d["background"];
    let mut scripts = if let Some(worker) = bg["service_worker"].as_str() {
        vec![worker]
    } else {
        strings(&bg["scripts"])
    };
    if let Some(page) = bg["page"].as_str() {
        scripts.push(page)
    }
    let mut mods = vec![];
    if !scripts.is_empty() {
        let code = scripts
            .into_iter()
            .map(|s| relative(&base.join(s), root))
            .collect::<Result<Vec<_>>>()?;
        mods.push(module(
            "ext-background",
            if bg["service_worker"].is_string() {
                "后台（service worker）"
            } else {
                "后台"
            },
            "后台上下文",
            "扩展上下文",
            "manifest",
            json!({"code":code,"config":{"类型":if bg["type"]=="module"{"module"}else{"经典"}}}),
        ));
    }
    for (i, row) in list(&d["content_scripts"]).iter().enumerate() {
        let n = i + 1;
        let code = strings(&row["js"])
            .iter()
            .map(|s| relative(&base.join(s), root))
            .collect::<Result<Vec<_>>>()?;
        mods.push(module(&format!("ext-content-{n}"),&format!("内容脚本 {n}"),"内容脚本","扩展上下文","manifest",json!({"code":code,"config":{"匹配网址":strings(&row["matches"]).join("、"),"注入时机":title(&row["run_at"],"document_idle"),"所有框架":if row["all_frames"]==true{"True"}else{"False"}}})));
    }
    let action = ["action", "browser_action", "page_action"]
        .iter()
        .find_map(|k| d.get(k).filter(|v| !empty(v)))
        .unwrap_or(&Value::Null);
    for (key, name, id) in [
        (val(&action["default_popup"]), "弹窗", "ext-popup"),
        (
            title(&d["options_ui"]["page"], val(&d["options_page"])),
            "选项页",
            "ext-options",
        ),
        (
            val(&d["side_panel"]["default_path"]),
            "侧边栏",
            "ext-sidepanel",
        ),
        (val(&d["devtools_page"]), "开发者工具页", "ext-devtools"),
    ] {
        if !key.is_empty() {
            mods.push(module(
                id,
                name,
                "扩展页面",
                "扩展上下文",
                "manifest",
                json!({"code":child(base,key,root,false)?}),
            ));
        }
    }
    for permission in strings(&d["permissions"])
        .into_iter()
        .chain(strings(&d["optional_permissions"]))
    {
        let api = permission.split('.').next().unwrap_or(permission);
        mods.push(module(
            &format!("perm-{permission}"),
            &format!("{permission} 权限"),
            "浏览器 API",
            "宿主 API",
            "manifest",
            json!({"match":[format!("chrome.{api}"),format!("browser.{api}")]}),
        ));
    }
    if !empty(&d["host_permissions"]) {
        mods.push(module(
            "host-permissions",
            "站点权限",
            "站点访问",
            "宿主 API",
            "manifest",
            json!({"config":{"站点":strings(&d["host_permissions"]).join("、")}}),
        ));
    }
    if !empty(&d["commands"]) {
        let config: Object = obj(&d["commands"])
            .map(|(k, v)| {
                (
                    k.to_owned(),
                    title(&v["suggested_key"]["default"], val(&v["description"])).into(),
                )
            })
            .collect();
        mods.push(module(
            "ext-commands",
            "快捷键命令",
            "命令",
            "宿主扩展点",
            "manifest",
            json!({"config":config,"match":["chrome.commands","browser.commands"]}),
        ));
    }
    Ok(report(format!("浏览器扩展 {} MV{}",val(&d["name"]),d["manifest_version"]),mods,names(&["执行线建议：后台、内容脚本、弹窗或侧边栏、选项页；交接物是 runtime / tabs 消息和 storage"]),names(&["后台","内容脚本","扩展页面"])))
}
pub(super) fn vscode(path: &Path, root: &Path) -> Result<Value> {
    let d = read_json(path)?;
    let c = &d["contributes"];
    let src = "package.json";
    let mut mods = vec![];
    let mut hints = vec![];
    let base = path.parent().unwrap();
    let entry = title(&d["main"], val(&d["browser"]));
    if !entry.is_empty() {
        let active = strings(&d["activationEvents"]).join("、");
        mods.push(module("vscode-extension-host","扩展主进程","扩展宿主","扩展上下文",src,json!({"code":child(base,entry,root,true)?,"config":{"激活事件":if active.is_empty(){"按贡献点自动"}else{&active}}})));
    }
    for item in list(&c["commands"]) {
        let id = item["command"].as_str().ok_or("命令缺少 command")?;
        mods.push(module(
            &format!("cmd-{id}"),
            title(&item["title"], id),
            "命令",
            "宿主扩展点",
            src,
            json!({"config":{"命令 ID":id,"分类":val(&item["category"])},"match":[id]}),
        ));
    }
    for (container, items) in obj(&c["views"]) {
        for item in list(items) {
            let id = item["id"].as_str().ok_or("视图缺少 id")?;
            mods.push(module(&format!("view-{id}"),title(&item["name"],id),"视图","宿主扩展点",src,json!({"config":{"所在容器":container,"类型":title(&item["type"],"tree")},"match":[id]})));
        }
    }
    for item in list(&c["customEditors"]) {
        let id = item["viewType"].as_str().ok_or("编辑器缺少 viewType")?;
        mods.push(module(
            &format!("editor-{id}"),
            title(&item["displayName"], id),
            "自定义编辑器",
            "宿主扩展点",
            src,
            json!({"match":[id]}),
        ));
    }
    let conf = &c["configuration"];
    let rows = if conf.is_object() {
        vec![conf]
    } else {
        list(conf).iter().collect()
    };
    let mut props = Object::new();
    for row in rows {
        for (k, v) in obj(&row["properties"]) {
            props.insert(
                k.into(),
                trim(title(&v["description"], val(&v["markdownDescription"])), 60).into(),
            );
        }
    }
    if !props.is_empty() {
        mods.push(module(
            "vscode-settings",
            "扩展设置",
            "设置",
            "配置",
            src,
            json!({"config":props,"match":props.keys().collect::<Vec<_>>()}),
        ));
        hints.push(
            "settings_source 可以设为 package.json（设置项在 contributes.configuration 里）".into(),
        );
    }
    for item in list(&c["languages"]) {
        let id = item["id"].as_str().ok_or("语言缺少 id")?;
        mods.push(module(
            &format!("lang-{id}"),
            &format!("语言 {id}"),
            "语言",
            "宿主扩展点",
            src,
            json!({"config":{"扩展名":strings(&item["extensions"]).join("、")},"match":[id]}),
        ));
    }
    if !empty(&c["keybindings"]) {
        let config: Object = list(&c["keybindings"])
            .iter()
            .map(|v| (val(&v["command"]).to_owned(), val(&v["key"]).into()))
            .collect();
        mods.push(module(
            "vscode-keybindings",
            "快捷键",
            "快捷键",
            "宿主扩展点",
            src,
            json!({"config":config}),
        ));
    }
    hints.push(
        "执行线建议：扩展主进程、Webview（如有）、语言服务器（如有）；交接物是命令和 webview 消息"
            .into(),
    );
    Ok(report(
        format!("VS Code 扩展 {}", title(&d["displayName"], val(&d["name"]))),
        mods,
        hints,
        names(&["扩展主进程", "Webview"]),
    ))
}
pub(super) fn editor(path: &Path, root: &Path, k: Kind) -> Result<Value> {
    let d = read_json(path)?;
    let base = path.parent().unwrap();
    let name = val(&d["name"]);
    if k == Kind::Obsidian {
        let entry = ["main.ts", "src/main.ts", "main.js"]
            .into_iter()
            .find(|f| base.join(f).is_file())
            .unwrap_or("");
        let m = module(
            "obsidian-plugin",
            title(&d["name"], title(&d["id"], "Obsidian 插件")),
            "插件主类",
            "扩展上下文",
            "manifest",
            json!({"code":child(base,entry,root,true)?,"config":{"最低版本":val(&d["minAppVersion"])},"match":["this.app"]}),
        );
        return Ok(report(
            format!("Obsidian 插件 {name}"),
            vec![m],
            names(&[
                "执行线建议：插件主类（onload / onunload）、视图、设置页；宿主扩展点来自 scan",
            ]),
            names(&["插件主类", "视图"]),
        ));
    }
    let mut mods = vec![module(
        "figma-main",
        "插件主线程（沙箱）",
        "主线程",
        "扩展上下文",
        "manifest",
        json!({"code":child(base,val(&d["main"]),root,true)?,"config":{"编辑器":strings(&d["editorType"]).join("、")},"match":["figma"]}),
    )];
    if let Some(ui) = d["ui"].as_str() {
        mods.push(module(
            "figma-ui",
            "插件界面（iframe）",
            "界面",
            "扩展上下文",
            "manifest",
            json!({"code":child(base,ui,root,true)?}),
        ))
    }
    Ok(report(
        format!("Figma 插件 {name}"),
        mods,
        names(&["交接物是 figma.ui.postMessage / onmessage"]),
        names(&["主线程", "界面"]),
    ))
}
fn front(path: &Path) -> Result<Value> {
    let text = text(path)?;
    let mut lines = text.lines();
    let mut config = json!({});
    if lines.next().is_none_or(|v| v.trim_end() != "---") {
        return Ok(config);
    }
    let mut saw_end = false;
    for line in lines {
        if line.starts_with("---") {
            saw_end = true;
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            if !v.is_empty() {
                config[k.trim()] = v.trim().trim_matches(['"', '\'']).into()
            }
        }
    }
    Ok(if saw_end { config } else { json!({}) })
}
pub(super) fn plugin(path: &Path, root: &Path) -> Result<Value> {
    let mut base = path;
    if path.is_file() {
        base = path.parent().unwrap();
        if base.ends_with(".claude-plugin") {
            base = base.parent().unwrap_or(base)
        }
    }
    let safe = |p: &Path| -> Result<bool> {
        if !p.exists() {
            return Ok(false);
        }
        relative(p, root)?;
        Ok(true)
    };
    let mut mods = vec![];
    let manifest = base.join(".claude-plugin/plugin.json");
    let meta = if safe(&manifest)? {
        read_json(&manifest)?
    } else {
        json!({})
    };
    let skills = base.join("skills");
    let mut entries = vec![];
    if safe(&skills)? {
        for sub in children(&skills)? {
            let p = sub.join("SKILL.md");
            if safe(&p)? && p.is_file() {
                entries.push(p)
            }
        }
    }
    let p = base.join("SKILL.md");
    if safe(&p)? {
        entries.push(p)
    }
    for p in entries {
        let dir = p.parent().unwrap();
        let config = front(&p)?;
        let name = title(
            &config["name"],
            dir.file_name().and_then(|n| n.to_str()).unwrap_or(""),
        );
        let scripts = dir.join("scripts");
        let mut code = vec![relative(&p, root)?];
        if safe(&scripts)? {
            for f in children(&scripts)?
                .into_iter()
                .filter(|f| f.is_file())
                .take(6)
            {
                code.push(relative(&f, root)?)
            }
        }
        mods.push(module(
            &format!("skill-{name}"),
            name,
            "Skill",
            "Agent 扩展",
            "plugin",
            json!({"what":trim(val(&config["description"]),120),"code":code}),
        ));
    }
    for (folder, id, kind) in [
        ("commands", "command", "斜杠命令"),
        ("agents", "agent", "子 Agent"),
    ] {
        let dir = base.join(folder);
        if !safe(&dir)? {
            continue;
        }
        for p in children(&dir)? {
            if !p.is_file() || p.extension().is_none_or(|e| e != "md") {
                continue;
            }
            let rel = relative(&p, root)?;
            let fm = front(&p)?;
            let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            let name = if id == "command" {
                format!("/{stem}")
            } else {
                stem.into()
            };
            mods.push(module(
                &format!("{id}-{stem}"),
                &name,
                kind,
                "Agent 扩展",
                "plugin",
                json!({"what":trim(val(&fm["description"]),120),"code":[rel]}),
            ));
        }
    }
    static HOOK_FILE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"[\w./\x24{}-]+\.(?:py|js|ts|sh|ps1|mjs)").unwrap());
    for file in ["hooks/hooks.json", ".claude/settings.json"] {
        let p = base.join(file);
        if !safe(&p)? {
            continue;
        }
        let data = read_json(&p)?;
        for (event, entries) in obj(&data["hooks"]) {
            for (i, row) in list(entries).iter().enumerate() {
                let commands: Vec<_> = list(&row["hooks"])
                    .iter()
                    .map(|h| val(&h["command"]))
                    .collect();
                let mut files = vec![];
                for cmd in &commands {
                    for m in HOOK_FILE.find_iter(cmd) {
                        let f = m.as_str();
                        let f = f
                            .strip_prefix("${CLAUDE_PLUGIN_ROOT}/")
                            .or_else(|| f.strip_prefix("$CLAUDE_PLUGIN_ROOT/"))
                            .unwrap_or(f);
                        files.extend(child(base, f, root, true)?);
                    }
                }
                mods.push(module(&format!("hook-{event}-{}",i+1),&format!("{event} 钩子"),"钩子","宿主扩展点","plugin",json!({"config":{"事件":event,"匹配工具":title(&row["matcher"],"全部"),"命令":trim(&commands.join(" ; "),160)},"code":files})));
            }
        }
    }
    for file in [".mcp.json", "mcp.json"] {
        let p = base.join(file);
        if !safe(&p)? {
            continue;
        }
        let data = read_json(&p)?;
        for (name, server) in obj(&data["mcpServers"]) {
            let mut args = vec![val(&server["command"])];
            args.extend(strings(&server["args"]));
            mods.push(module(&format!("mcp-{name}"),&format!("MCP {name}"),"MCP 服务","外部服务","plugin",json!({"config":{"启动":trim(&args.join(" "),160),"类型":title(&server["type"],"stdio")},"match":[format!("mcp__{name}")]})));
        }
    }
    let name = title(
        &meta["name"],
        base.file_name().and_then(|s| s.to_str()).unwrap_or(""),
    );
    Ok(report(format!("Claude Code 插件或技能目录 {name}：{} 个部件",mods.len()),mods,names(&["Agent 扩展的“执行线”通常是：Agent 会话（Skill 和命令在这里生效）、钩子进程、MCP 服务进程"]),names(&["Agent 会话","钩子进程","MCP 服务"])))
}
