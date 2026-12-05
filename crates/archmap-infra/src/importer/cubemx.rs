use super::*;
use crate::source_code;
use std::collections::BTreeMap;
struct Sources {
    files: BTreeMap<String, String>,
    first: BTreeMap<String, String>,
}
impl Sources {
    fn open(root: &Path) -> Result<Self> {
        let mut files_by_name = BTreeMap::new();
        let mut first = BTreeMap::new();
        for p in files(root, usize::MAX)? {
            let Some(lang) = source_code::language(&p) else {
                continue;
            };
            if fs::metadata(&p).map_err(|e| e.to_string())?.len() > 2_000_000 {
                continue;
            }
            let rel = relative(&p, root)?;
            let body = text(&p)?;
            for d in source_code::definitions(&body, lang) {
                if d.block {
                    first.entry(d.name).or_insert_with(|| rel.clone());
                }
            }
            files_by_name.insert(rel, body);
        }
        Ok(Self {
            files: files_by_name,
            first,
        })
    }
    fn anchor(&self, name: &str) -> Option<String> {
        self.first.get(name).map(|f| format!("{f}:{name}"))
    }
    fn capture(&self, re: &Regex) -> BTreeSet<String> {
        self.files
            .values()
            .flat_map(|s| s.lines())
            .flat_map(|s| re.captures_iter(s))
            .map(|m| m[1].to_owned())
            .collect()
    }
    fn aliases(&self, handle: &str) -> (BTreeSet<String>, BTreeSet<String>) {
        let names = self.capture(
            &Regex::new(&format!(
                r"[\w:<>]+\s+(\w+)\s*[({{]\s*&{}\b",
                regex::escape(handle)
            ))
            .unwrap(),
        );
        static QUOTED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#""([^"]+)""#).unwrap());
        let mut labels = BTreeSet::new();
        for name in &names {
            let re = Regex::new(&format!(
                r"\{{\s*{}\s*,\s*\{{([^}}]*)\}}",
                regex::escape(name)
            ))
            .unwrap();
            for list in self.capture(&re) {
                labels.extend(QUOTED.captures_iter(&list).map(|c| c[1].to_owned()))
            }
        }
        (names, labels)
    }
}
fn push(m: &mut Value, field: &str, value: Value) {
    if m[field].is_null() {
        m[field] = json!([])
    }
    m[field].as_array_mut().unwrap().push(value)
}
fn cfg(m: &mut Value, key: &str, v: &str) {
    m["config"][key] = v.into();
}
// The public import --json stream preserves the original field order, including
// initially empty lists populated later by pin, IRQ, DMA, and source discovery.
fn pending(mut m: Value, lists: &[&str], config: bool) -> Value {
    for key in lists {
        m[*key] = json!([]);
    }
    if config && m.get("config").is_none() {
        m["config"] = json!({});
    }
    m
}
fn values<'a>(props: &'a Object, pattern: &str) -> Vec<&'a str> {
    let re = Regex::new(pattern).unwrap();
    props
        .iter()
        .filter(|(k, _)| re.is_match(k))
        .map(|(_, v)| val(v))
        .collect()
}
fn get<'a>(props: &'a Object, k: &str) -> &'a str {
    props.get(k).and_then(Value::as_str).unwrap_or("")
}
fn minimal(v: Value) -> Value {
    Value::Object(
        obj(&v)
            .filter(|(_, v)| !empty(v))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect(),
    )
}
fn core(ip: &str) -> &str {
    ip.strip_prefix("USB_").unwrap_or(ip)
}
fn owner<'a>(ips: &[&'a str], signal: &str) -> Option<&'a str> {
    let mut found = None;
    let mut n = 0;
    for &ip in ips {
        for name in [ip, core(ip)] {
            if (signal == name
                || signal
                    .strip_prefix(name)
                    .is_some_and(|s| s.starts_with('_')))
                && name.len() > n
            {
                found = Some(ip);
                n = ip.len()
            }
        }
    }
    found
}
fn kind_for(ip: &str) -> (&'static str, &'static str) {
    static KINDS: LazyLock<Vec<(Regex, String, String)>> = LazyLock::new(|| {
        list(&CATALOG["ioc_kinds"])
            .iter()
            .map(|r| {
                (
                    Regex::new(val(&r[0])).unwrap(),
                    val(&r[1]).to_owned(),
                    val(&r[2]).to_owned(),
                )
            })
            .collect()
    });
    KINDS
        .iter()
        .find(|(re, _, _)| re.is_match(ip))
        .map(|(_, k, g)| (k.as_str(), g.as_str()))
        .unwrap_or(("外设", "外设"))
}
fn defined_by(code: &Sources, ip: &str) -> Vec<String> {
    let re = Regex::new(&format!(r"^MX_{}(?:_\w+)?_Init$", regex::escape(ip))).unwrap();
    code.first
        .keys()
        .filter(|name| re.is_match(name))
        .cloned()
        .collect()
}
pub(super) fn run(path: &Path, root: &Path) -> Result<Value> {
    let mut props = Object::new();
    let input = text(path)?;
    for line in input.lines().filter(|l| !l.starts_with('#')) {
        if let Some((k, v)) = line.split_once('=') {
            props.insert(
                k.trim().into(),
                v.replace(r"\:", ":")
                    .replace(r"\#", "#")
                    .replace(r"\n", " ")
                    .trim()
                    .into(),
            );
        }
    }
    let code = Sources::open(root)?;
    let ips = values(&props, r"^Mcu\.IP\d+$");
    let pins = values(&props, r"^Mcu\.Pin\d+$");
    let real: Vec<_> = ips
        .iter()
        .copied()
        .filter(|ip| !matches!(*ip, "NVIC" | "RCC" | "DMA" | "GPIO"))
        .collect();
    let mcu = if get(&props, "Mcu.UserName").is_empty() {
        get(&props, "Mcu.Name")
    } else {
        get(&props, "Mcu.UserName")
    };
    static RTOS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(Tasks|Queues|Timers|Mutexes|Semaphores|BinarySemaphores|CountingSemaphores|Events|FootprintOK)\d*$").unwrap()
    });
    let mut mods = Object::new();
    let mut hints = vec![];
    for &ip in &real {
        let (kind, group) = kind_for(ip);
        let prefix = format!("{ip}.");
        let config: Object = props
            .iter()
            .filter_map(|(k, v)| {
                let name = k.strip_prefix(&prefix)?;
                (!k.ends_with(".IPParameters")
                    && !k.ends_with(".IPParametersWithoutCheck")
                    && !(ip == "FREERTOS" && RTOS.is_match(name)))
                .then_some((name.into(), v.clone()))
            })
            .collect();
        mods.insert(
            ip.into(),
            pending(
                module(
                    ip,
                    ip,
                    kind,
                    group,
                    "CubeMX",
                    json!({"config":config,"match":[ip]}),
                ),
                &["pins", "irq", "dma", "code"],
                true,
            ),
        );
    }
    let mut gpio = pending(
        module("gpio", "GPIO", "GPIO", "外设", "CubeMX", json!({})),
        &["pins", "irq", "code", "match"],
        false,
    );
    for pin in &pins {
        let signal = get(&props, &format!("{pin}.Signal"));
        let mode = get(&props, &format!("{pin}.Mode"));
        if let Some(vp) = pin.strip_prefix("VP_") {
            let ip = owner(&real, signal.split("_VS_").next().unwrap_or(signal))
                .or_else(|| owner(&real, vp));
            if let Some(ip) = ip.filter(|_| !mode.is_empty()) {
                cfg(
                    &mut mods[ip],
                    "虚拟功能",
                    &format!(
                        "{}（{mode}）",
                        if signal.is_empty() { pin } else { &signal }
                    ),
                );
            }
            continue;
        }
        let label = get(&props, &format!("{pin}.GPIO_Label"));
        let e = minimal(
            json!({"pin":pin.split(['-',' ']).next(),"signal":signal,"label":label,"mode":mode}),
        );
        if let Some(ip) = owner(&real, signal) {
            push(&mut mods[ip], "pins", e)
        } else if signal.is_empty() || signal.starts_with("GPIO") || signal.starts_with("GPXTI") {
            push(&mut gpio, "pins", e);
            if !label.is_empty() {
                push(&mut gpio, "match", format!("{label}_Pin").into());
            }
        }
    }
    static IRQ: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^NVIC\.(\w+_IRQn)$").unwrap());
    static SYSTEM: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(NonMaskableInt|HardFault|MemoryManagement|BusFault|UsageFault|SVCall|DebugMonitor|PendSV|SysTick)_IRQn$").unwrap()
    });
    let mut table = Object::new();
    for (k, v) in &props {
        let Some(cap) = IRQ.captures(k) else { continue };
        let irq = &cap[1];
        let f: Vec<_> = val(v).split(':').collect();
        if f[0] != "true" {
            continue;
        }
        let pri = f.get(1).copied().unwrap_or("");
        let sub = f.get(2).copied().unwrap_or("");
        if f.len() >= 3 {
            table.insert(irq.into(), format!("抢占 {pri} / 子 {sub}").into());
        }
        if SYSTEM.is_match(irq) {
            continue;
        }
        let entry = json!({"name":irq,"priority":pri,"sub":sub});
        let handler = format!("{}_IRQHandler", irq.trim_end_matches("_IRQn"));
        let mut any = false;
        for &ip in &real {
            let re = Regex::new(&format!(r"(?:^|_){}(?:_|$)", regex::escape(core(ip)))).unwrap();
            if re.is_match(irq) {
                any = true;
                push(&mut mods[ip], "irq", entry.clone());
                if let Some(a) = code.anchor(&handler) {
                    push(&mut mods[ip], "code", a.into());
                    push(&mut mods[ip], "match", handler.clone().into());
                }
            }
        }
        if irq.starts_with("EXTI") {
            any = true;
            push(&mut gpio, "irq", entry);
        }
        if !any
            && !irq
                .strip_prefix("DMA")
                .and_then(|s| s.chars().next())
                .is_some_and(|c| c.is_ascii_digit())
        {
            hints.push(format!("中断 {irq}（优先级 {pri}）没有对应到外设"))
        }
    }
    let requests = values(&props, r"^Dma\.Request\d+$");
    let mut dma = pending(
        module("dma", "DMA", "DMA", "外设", "CubeMX", json!({})),
        &["code"],
        true,
    );
    for &req in &requests {
        let begin = format!("Dma.{req}.");
        let prefix = props
            .keys()
            .find_map(|k| {
                k.starts_with(&begin)
                    .then(|| k.strip_suffix(".Instance"))
                    .flatten()
            })
            .unwrap_or("");
        let field = |k| get(&props, &format!("{prefix}.{k}"));
        let translate = |v: &str| {
            CATALOG["dma"]
                .get(v)
                .and_then(Value::as_str)
                .unwrap_or(v)
                .to_owned()
        };
        let stream = field("Instance");
        let dir = translate(field("Direction"));
        let mode = translate(field("Mode"));
        if let Some(ip) = owner(&real, req) {
            push(
                &mut mods[ip],
                "dma",
                minimal(
                    json!({"request":req,"stream":stream,"dir":dir,"mode":mode,"priority":field("Priority").replace("DMA_PRIORITY_","")}),
                ),
            );
        }
        cfg(
            &mut dma,
            req,
            &[stream, &dir, &mode]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" · "),
        );
    }
    static CLOCK: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)Freq_Value|FREQ_VALUE|_VALUE$|SYSCLKSource|PLL[MNPQR]$").unwrap()
    });
    static KEEP: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"SYSCLK|HCLK|APB1Freq|APB2Freq|HSE_VALUE|PLLSource|SYSCLKSource|PLL[MNPQ]$")
            .unwrap()
    });
    let clocks: Object = props
        .iter()
        .filter_map(|(k, v)| {
            k.strip_prefix("RCC.")
                .filter(|_| CLOCK.is_match(k))
                .map(|s| (s.to_owned(), v.clone()))
        })
        .collect();
    if !clocks.is_empty() {
        let keep: Object = clocks
            .iter()
            .filter(|(k, _)| KEEP.is_match(k))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        let mut clock = module(
            "rcc",
            "RCC 时钟树",
            "时钟",
            "系统",
            "CubeMX",
            json!({"config":if keep.is_empty(){clocks}else{keep}}),
        );
        if let Some(anchor) = code.anchor("SystemClock_Config") {
            clock["code"] = json!([anchor]);
        }
        mods.insert("RCC".into(), clock);
    }
    let rtos = real.iter().find(|ip| ip.starts_with("FREERTOS")).copied();
    if let Some(ip) = rtos {
        let mut objects = Object::new();
        for (k, v) in &props {
            if let Some(cap) = k.strip_prefix("FREERTOS.").and_then(|k| RTOS.captures(k)) {
                let kind = &cap[1];
                if kind == "FootprintOK" {
                    continue;
                }
                let items = objects
                    .entry(kind)
                    .or_insert(json!([]))
                    .as_array_mut()
                    .unwrap();
                items.extend(val(v).split(';').filter(|s| !s.is_empty()).map(Value::from));
            }
        }
        for (kind, items) in objects {
            for item in strings(&items) {
                let f: Vec<_> = item.split(',').collect();
                if kind == "Tasks" && f.len() >= 4 {
                    cfg(
                        &mut mods[ip],
                        &format!("任务 {}", f[0]),
                        &format!("入口 {}，优先级 {}，栈 {}", f[3], f[1], f[2]),
                    );
                    hints.push(format!(
                        "RTOS 任务 {}（入口 {}，优先级 {}）：可作为一条执行线",
                        f[0], f[3], f[1]
                    ));
                    push(&mut mods[ip], "match", f[3].into());
                } else {
                    let k = match kind.as_str() {
                        "Tasks" => "任务",
                        "Queues" => "队列",
                        "Timers" => "软件定时器",
                        "Mutexes" => "互斥锁",
                        "Semaphores" => "信号量",
                        "BinarySemaphores" => "二值信号量",
                        "CountingSemaphores" => "计数信号量",
                        "Events" => "事件组",
                        o => o,
                    };
                    cfg(
                        &mut mods[ip],
                        &format!("{k} {}", f[0]),
                        &f.iter()
                            .skip(1)
                            .take(3)
                            .copied()
                            .collect::<Vec<_>>()
                            .join("，"),
                    );
                    hints.push(format!("RTOS {k} {}：可作为段与段之间的交接物", f[0]));
                    push(&mut mods[ip], "match", f[0].into());
                }
            }
        }
    }
    for &ip in &real {
        let m = &mut mods[ip];
        let mut defs = defined_by(&code, ip);
        if defs.is_empty() {
            defs = defined_by(&code, core(ip))
        }
        for name in defs {
            if let Some(a) = code.anchor(&name) {
                if !strings(&m["code"]).contains(&a.as_str()) {
                    if m["code"].is_null() {
                        m["code"] = json!([])
                    }
                    m["code"].as_array_mut().unwrap().insert(0, a.into());
                }
            }
        }
        let re = Regex::new(&format!(r"\b(\w+)\.Instance\s*=\s*{}\b", regex::escape(ip))).unwrap();
        let handles = code.capture(&re);
        if !handles.is_empty() {
            cfg(
                m,
                "句柄",
                &handles
                    .iter()
                    .map(String::as_str)
                    .collect::<Vec<_>>()
                    .join("、"),
            );
        }
        for h in handles {
            push(m, "match", h.clone().into());
            let (wrappers, aliases) = code.aliases(&h);
            if !aliases.is_empty() {
                cfg(
                    m,
                    "软件里的名字",
                    &aliases
                        .iter()
                        .map(String::as_str)
                        .collect::<Vec<_>>()
                        .join("、"),
                );
            }
            for n in wrappers.into_iter().chain(aliases) {
                push(m, "match", n.into());
            }
        }
    }
    if !empty(&gpio["pins"]) {
        if let Some(a) = code.anchor("MX_GPIO_Init") {
            push(&mut gpio, "code", a.into())
        }
        mods.insert("GPIO".into(), gpio);
    }
    if !empty(&dma["config"]) {
        if let Some(a) = code.anchor("MX_DMA_Init") {
            push(&mut dma, "code", a.into())
        }
        mods.insert("DMA".into(), dma);
    }
    if !table.is_empty() {
        mods.insert(
            "NVIC".into(),
            module(
                "nvic",
                "NVIC 中断表",
                "中断控制器",
                "系统",
                "CubeMX",
                json!({"config":table}),
            ),
        );
    }
    let mut out = vec![];
    for (_, mut m) in mods {
        let tokens = strings(&m["match"])
            .into_iter()
            .filter(|v| v.chars().count() >= 3)
            .collect::<BTreeSet<_>>();
        m["match"] = json!(tokens);
        out.push(minimal(m));
    }
    let summary = format!(
        "{mcu}：{} 个外设或中间件，{} 个引脚设置，{} 路 DMA",
        real.len(),
        pins.len(),
        requests.len()
    );
    Ok(report(
        summary,
        out,
        hints,
        names(&[
            "启动",
            "中断",
            if rtos.is_some() {
                "RTOS 任务"
            } else {
                "主循环"
            },
        ]),
    ))
}
