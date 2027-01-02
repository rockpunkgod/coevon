<div align="center">

# 🗺️ Coevon v1.3

**English** · [简体中文](README.zh-CN.md) · [Español](README.es.md) · [Français](README.fr.md) · [Русский](README.ru.md) · [العربية](README.ar.md)

### The open-source Shared Model Interaction (SMI) harness that lets anyone run a large software project.

**You stay in control, engineers see everything, and AI works within limits.** Models stay swappable — Coevon is the shared map, scope guard, and evidence layer around them. It turns any codebase into a map you can read and click through, helps you say what may change, and reports in plain words what an AI tool did. The facts come from static analysis on your own computer, not from a model's guess. Works with **Claude Code, Codex, Cursor** and other tools on **Windows, macOS and Linux**.

[![CI](https://github.com/rockpunkgod/coevon/actions/workflows/ci.yml/badge.svg)](https://github.com/rockpunkgod/coevon/actions/workflows/ci.yml)
[![Release](https://img.shields.io/badge/Release-v1.4.1-2EA44F?style=flat-square)](https://github.com/rockpunkgod/coevon/releases/tag/v1.4.1)
[![Platform](https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-0078D6?style=flat-square)](https://github.com/rockpunkgod/coevon#one-line-install-macos-linux-windows)
[![Core](https://img.shields.io/badge/Core-Rust%20%2B%20WinUI%203%20%2B%20AppKit%20%2B%20GTK%204-DEA584?style=flat-square&logo=rust)](https://github.com/rockpunkgod/coevon)
[![Protocol](https://img.shields.io/badge/MCP-Cursor%20%7C%20Claude%20Code%20%7C%20Codex-6E40C9?style=flat-square)](https://modelcontextprotocol.io)
[![License: Apache-2.0](https://img.shields.io/badge/License-Apache_2.0-blue?style=flat-square)](LICENSE)

[Manifesto (SMI)](MANIFESTO.md) · [Linux Kernel Demo](#-real-world-proof-linux-kernel-maps--upstream-patch) · [60s Quick Start](#-quick-start) · [Interactive Demo](#-demos--screenshots) · [Highlights](#-core-highlights) · [Benchmarks](#-real-world-benchmarks) · [MCP](#-native-mcp-integration-cursor--claude-code--codex) · [Contributing](CONTRIBUTING.md)

</div>

---

<a href="https://rockpunkgod.github.io/coevon/video/coevon-v1.3-en.mp4"><img src="docs/demo/video/coevon-v1.3-en.webp" alt="Watch the Coevon v1.3 film (96 s, sound on)" width="100%"/></a>

<p align="center"><a href="https://rockpunkgod.github.io/coevon/video/coevon-v1.3-en.mp4">▶ Watch the Coevon v1.3 film (96 s, sound on)</a></p>

> **Try it in 60 seconds:** [One-line install (macOS / Linux / Windows)](#one-line-install-macos-linux-windows) · [Download v1.4.1](https://github.com/rockpunkgod/coevon/releases/tag/v1.4.1) · [Live Demo: Coevon](https://rockpunkgod.github.io/coevon/) · [Live Demo: Full Linux Kernel (96k files)](https://rockpunkgod.github.io/coevon/linux/) · [Live Demo: Linux `net/ipv4`](https://rockpunkgod.github.io/coevon/linux-ipv4/)
>
> **Linux kernel track record:** 1 commit in **Linux mainline `master`** ([`5a448d46a7cc`](https://github.com/torvalds/linux/commit/5a448d46a7ccedc553b3fc549eca75f12437d0a7)) · 1 driver fix **applied to `iio.git` (`fixes-togreg`)** ([`al3010`](https://lore.kernel.org/all/20270101141429.994-1-carsonwhite060@gmail.com/), *not yet in Linus's mainline*) · 1 series with **arm64 hardware `Tested-by`** ([`iio-rescale`](https://lore.kernel.org/all/20261231031421.614-1-carsonwhite060@gmail.com/)) · active reviews & submissions across **7 kernel subsystems** — [full verified table](#-real-world-proof-linux-kernel-maps--upstream-patch).

---

## See it, limit it, check it

Install once (CLI, native desktop app, and code reader; checks SHA-256) and try it in any Git repo — no config file and no AI sign-in needed for your first run:

```sh
# macOS / Linux (no sudo, installs into ~/.local)
curl -fsSL https://rockpunkgod.github.io/coevon/install.sh | sh
```

```powershell
# Windows (PowerShell)
irm https://rockpunkgod.github.io/coevon/install.ps1 | iex
```

Start with one command — draw the map, or check what an AI tool just changed:

```sh
coevon map .                                       # draw the project and open the map
coevon report --allow src/orders --test "npm test" # what changed, what it affects, and if it kept to the limit
```

Need more? `coevon trace "Order 42 was not found"` locates code behind an error or URL, `coevon entry` lists only what an AI tool needs to read next, and `coevon blocked` shows edits the guard refused and whether they link to your allowed files.

![coevon report](docs/demo/video/report-en.png)

| What you need | What Coevon does | Where |
| --- | --- | --- |
| **Understand it** | Every step on the map links to real code. `coevon trace` goes from an error or an address to the lines behind it. In the desktop app, a small model of your choice can explain a feature in everyday language when you ask. | Map and trace: all platforms. Explanations: desktop app |
| **Change it safely** | Green features may change, red ones stay locked. Direct edits outside the limit by Codex and Claude Code are blocked, and a commit check stops files changed any other way. Try a change in a separate copy, and undo a merged one with one click. | Edit guard and commit check: all platforms. Trial copies and undo: desktop app |
| **Check it clearly** | `coevon report` works after any tool, and Claude Code and Codex can show it each time they finish. It says what changed, what else uses it, whether it stayed inside the allowed files, whether your test passed, and what to try by hand. | All platforms |
| **Spend less** | `entry`, `blast` and `slice` answer in 500 bytes by default, so an AI tool reads lines instead of whole folders. The index only rereads changed files. MCP is optional. | All platforms |
| **Go as deep as you like** | The first view is simple. One click leads to call chains, source, diffs and the evidence behind each statement. | All platforms; source and diffs in the desktop app |
| **Start quickly** | One-line install and one command to connect an AI tool. Web projects and Python get the most attention: routes, page components, requests and messages are linked to each other. | All platforms |

**Let it run by itself.** Connect your AI tool once. From then on, Claude Code and Codex end each task with the report, and files outside the limit stay out of your commits. `coevon guide` lists the ids to allow.

```sh
coevon init --agents --report --test "npm test"
coevon init --agents --allow file:src/orders.py --commits
```

**Review a blocked edit.** Run `coevon blocked`. If `src/tax.py` is listed as connected and you have checked it, run `coevon blocked --allow src/tax.py --reason "Apply the same rounding rule"`. The reason is optional. The **Changes** page and `coevon report` show the approval, including its original link and local account label when available. Clearing refusals keeps the approval until you reset the limit.

**Known limits.** The edit guard covers direct edits. What an AI changes with a terminal command is caught in the report and at the commit, not before it happens, and a person can skip a commit check on purpose. Calls that are only decided while a program runs can be missing from the map, and no report can tell whether a change is what you had in mind.

**The desktop app.** Each system has a window of its own: WinUI on Windows, AppKit on macOS, GTK 4 on Linux. They share one engine and have the same features. The one-line install brings it along on every system. On Linux it needs GTK 4.14 and libadwaita 1.5 (Ubuntu 24.04, Debian 13, Fedora 40 or later).

**Tested on ourselves and on Linux.** Coevon is developed with [its own map](docs/arch-map.json). The Linux kernel, with 96,080 files, is our test of how far it scales.

---

## Start with a feature (desktop app)

New projects open on the **Feature map**. Select the orders API to see which pages might need a check. Review the allowed files before creating a trial copy. The task report calls out changes outside that scope, distinguishes test results from the author's description and suggests a manual check. Open **Details** for the underlying code and diff.

**Project check** compares web requests with local routes, checks C# desktop requests against Rust field names and types where the values are explicit, and finds broken or missing Fluent translations. Expand a finding to see the source locations. In Coevon's own map, search for `prepareTrial` to see how the desktop passes a trial to the host.

If the problem only appears at runtime, choose **Locate error** in **Project check**. Paste the stack frames to find matching lines in the current checkout and the steps that reference those files. This lookup runs locally.

In **Connect AI tools**, add project instructions or preview the changes with `coevon init --agents --preview`. Start with `coevon entry`, check nearby dependencies with `coevon blast <ID>`, then read only the lines you need with `coevon slice path:15-35`. Run `coevon index` after edits. [See the walkthrough, optional edit checks and compact MCP setup](docs/feature-map.md#连接编辑器).

Open **Investigate** to trace a stack, URL or button label, inspect shared state and Git co-changes, or sample runtime values. Shift-drag over a chain and choose **Boundary tests**. Coevon tests Python, Node.js, C/C++ and Rust functions in temporary Git worktrees. It checks signed values, overflow and division by zero, including Linux IIO rescale arithmetic. It shows each failure's input, expected and actual result on the map. No reproduction script is required. [See the CLI and MCP examples](docs/signals.md#cli-and-read-only-mcp).

How the three windows are held to the same features, and what differs by system: [the desktop app on each system](docs/coevon-native-desktop.md).

## 🐧 Real-World Proof: Linux Kernel Maps & Upstream Patch

Rather than replacing kernel fuzzers (Syzkaller) or rule-based scanners (Smatch, Coccinelle), we stress-tested Coevon's zero-LLM C mapper (with `#ifdef` conditional body recovery and C callback/route dispatch tracing), boundary tests, and scoped fix loop directly on the **Linux kernel**:

| Interactive Offline Map (Zero Install) | Scope & Structure | Preview |
| --- | --- | --- |
| **[Open Full Linux Kernel Map](https://rockpunkgod.github.io/coevon/linux/)** | **96,080 files · 6,284 dirs · 18 embedded subsystem maps** — Kbuild dependency graph & clickable subsystem treemap | [<img src="docs/demo/linux/linux.png" alt="Linux Kernel Source Overview" width="320"/>](https://rockpunkgod.github.io/coevon/linux/) |
| **[Open Linux `net/ipv4` Map](https://rockpunkgod.github.io/coevon/linux-ipv4/)** | **12 stages · 80 steps** starting from `tcp_v4_rcv` (`tcp_ipv4.c` / `tcp_input.c`) with upstream/downstream impact tracing | [<img src="docs/demo/linux/ipv4-full.png" alt="Linux net/ipv4 Architecture Map" width="320"/>](https://rockpunkgod.github.io/coevon/linux-ipv4/) |
| **[Open Linux `iio-rescale` Map](https://rockpunkgod.github.io/coevon/linux-iio/)** | Exact `drivers/iio/afe/iio-rescale.c` module traced for the upstream kernel fix below | [<img src="docs/demo/linux/iio.png" alt="Linux IIO Rescale Module Map" width="320"/>](https://rockpunkgod.github.io/coevon/linux-iio/) |

### Upstream Linux Kernel Track Record (All Publicly Verifiable)

*Status tiers are strictly separated below: **Mainline** (`torvalds/linux.git` `master`), **Applied to subsystem tree** (not yet in Linus's mainline or a released kernel), **Maintainer-reviewed / Hardware-tested** (not yet applied), and **Submitted** (awaiting review). Traced with Coevon + Codex + local KUnit/QEMU verification unless noted.*

| Status | Subsystem & Patch | Verified Details & Upstream Link |
| --- | --- | --- |
| **✅ Mainline (`master`)** | `net` / `docs` — `ethtool` C33 PSE substate list | **`Reviewed-by: Köry Maincent`**, applied to `netdev/net.git` by Jakub Kicinski and merged into **`torvalds/linux.git` `master`** (`v7.5-rc1` networking pull); credits Coevon in commit message — [commit `5a448d46a7cc`](https://github.com/torvalds/linux/commit/5a448d46a7ccedc553b3fc549eca75f12437d0a7) |
| **✅ Applied (`iio.git` `fixes-togreg`)** | `iio` (`light`) — `al3010` writable lowest-range scale (`0.0186`) | **`Reviewed-by: David Heidelberg`**, **applied to `fixes-togreg` branch of `iio.git`** by Jonathan Cameron (*not yet in Linus's mainline or a released kernel*) — [`lore.kernel.org`](https://lore.kernel.org/all/20270101141429.994-1-carsonwhite060@gmail.com/) |
| **🧪 Hardware `Tested-by` (v2 prep)** | `iio` (`afe`) — `iio-rescale` `S32_MIN` fixed-point scale (`[PATCH 0/2]`) | **`Tested-by: Yu-Ti Kuo`** on `x86_64` UML (`iio/testing`) and **`arm64` hardware (Orange Pi 5 Plus / RK3588, 59/59 KUnit)**; reviewed by Jonathan Cameron, preparing v2 — [`lore.kernel.org`](https://lore.kernel.org/all/20261231031421.614-1-carsonwhite060@gmail.com/) |
| **👀 Maintainer-reviewed (v2 prep)** | `iio` (`imu`) — `fxos8700` rate preservation, standby validation & mutex (`[PATCH 0/4]`) | Patches `1/4`–`3/4` reviewed by Jonathan Cameron (macro naming, `devm_mutex_init`, error-path readability); preparing v2 — [`lore.kernel.org`](https://lore.kernel.org/all/20270101141356.66-1-carsonwhite060@gmail.com/) |
| **👀 Maintainer-reviewed (v2 prep)** | `iio` (`gyro`) — `fxas21002c` 12.5 Hz fractional rate round-trip (`[PATCH]`) | Reviewed by Jonathan Cameron (one-line `unsigned int` loop cleanup); preparing v2 — [`lore.kernel.org`](https://lore.kernel.org/all/20270101141439.1713-1-carsonwhite060@gmail.com/) |
| **👀 Maintainer-confirmed** | `iio` (`temperature`) — `max31856` double-applied cold-junction offset (`[PATCH]`) | Datasheet interpretation agreed by Jonathan Cameron; CC'd driver contributor Andrea for co-review — [`lore.kernel.org`](https://lore.kernel.org/all/20270101121413.826-1-carsonwhite060@gmail.com/) |
| **🔧 Hardware-iterating (`RFC`)** | `iio` (`adc`) — `twl6030-gpadc` Galaxy Tab 2 ALS voltage (`[RFC PATCH 0/3]`) | Reproduced and iterated on real TWL6032 hardware with Andreas Kemnade (shunt probe & `in_voltage4_input` verified; investigating `in_current0_raw` readback) — [`lore.kernel.org`](https://lore.kernel.org/all/20261231031457.56-1-carsonwhite060@gmail.com/) |
| **💬 Split plan agreed (`v4`)** | `iio` (`afe`) — `iio-rescale` negative-scale offset sign bug (`[PATCH v4 1/2 & 2/2]`) | 62/62 KUnit passing (`x86_64` & `i386`); split-patch direction agreed with Jonathan Cameron & Andy Shevchenko — [`lore.kernel.org`](https://lore.kernel.org/all/20261213041557.180-1-carsonwhite060@gmail.com/) · [write-up](https://dev.to/carson_white_52bb94614a48/how-a-zero-llm-c-architecture-map-helped-trace-a-linux-kernel-bug-iio-rescale-coevon-v11-5cg) |
| **📤 Submitted (awaiting review)** | `hwmon` (`ina3221`), `rtc` (6 patches `v2`), `power: supply` (`0/2`), `backlight` (`pwm_bl`), `leds: rgb` (`0/2`) | [`ina3221`](https://lore.kernel.org/all/20261231063016.831-1-carsonwhite060@gmail.com/) (Sashiko: 0 issues) · [`rtc` day-of-year `v2 0/4`](https://lore.kernel.org/all/20261219143909.1935-1-carsonwhite060@gmail.com/) + [`moxart`](https://lore.kernel.org/all/20261219143902.1921-1-carsonwhite060@gmail.com/) + [`optee`](https://lore.kernel.org/all/20261219143851.1907-1-carsonwhite060@gmail.com/) (Sashiko: 0 issues) · [`power: supply 0/2`](https://lore.kernel.org/all/20261231062950.815-1-carsonwhite060@gmail.com/) (`axp20x_battery` + `core`) · [`pwm_bl`](https://lore.kernel.org/all/20270101080456.2304-1-carsonwhite060@gmail.com/) · [`leds: rgb 0/2`](https://lore.kernel.org/all/20261231063032.847-1-carsonwhite060@gmail.com/) (revising v2 after Sashiko review) |

---

## 💡 Why Coevon?

Whether you're **transitioning from Vibe Coding toy repos to a real project** or a **professional engineer onboarding onto an unfamiliar codebase, writing features, or reviewing large PRs**, the same engineering pain points hit hard:

| Everyday Pain Point | With Coevon v1.3 |
| --- | --- |
| Architecture diagrams go stale the day they're drawn | **Schema 2 Code Anchors**: every step & interface binds to real symbols and call graphs — code drift is flagged automatically |
| Changing one function or reviewing a big PR risks hidden blast radius | **Infinite Drill-Down + Impact Analysis (`impact`)**: double-click from system stages to functions & source; trace upstream/downstream blast radius in one click |
| AI agents silently edit out-of-scope files or rubber-stamp their own work | **Scoped Change Orders + Out-of-Bounds Detection + Optional Strict Review**: uncommitted edits light up on the map split into *In Scope* vs *Out of Scope*; strict mode enforces isolated Git worktrees & independent read-only review |
| Multiple agents collide in one workspace; rate limits wipe out progress | **Isolated Git Worktree per Task + Resume / Cross-Agent Handoff**: stop anytime with checkpoints preserved, resume or hand off to another model |
| Fear of silent `commit`, `stash`, or `rebase` corrupting your branch | **Zero Silent Git Mutations**: never commits or merges behind your back — you inspect every diff & evidence and explicitly confirm ff-only merge |

> **Dogfooded from day one**: Coevon builds *itself* using its own [`docs/arch-map.json`](docs/arch-map.json) — dispatching, reviewing, and merging its own features across isolated Git worktrees.

### 🧭 Philosophy: Shared Model Interaction (SMI)

The breakthrough of the GUI was letting you **point at a file** instead of describing it. AI Chat dragged us back into describing everything in prose — which repo, what architecture, what to change, what not to touch, and what "done" means.

**Coevon** (*Co-evolution*) is the **harness for Shared Model Interaction (SMI)** — everything *around* the model: `CLI (Command) → GUI (Object) → Chat (Prompt) → Agent (Goal) → SMI (Intent + Shared Model)`. Other tools help AI write faster (worktree orchestrators) or read cheaper (code-graph MCPs); Coevon joins the shared map, enforceable file boundary, and real diff/test evidence into one human-in-control loop. Guided by seven principles — *Point not describe · Intent not instruction · State not transcripts · Preview not speculate · Decide not micromanage · Evidence not claims · Evolve not reset* — Coevon v1.3 proves SMI in software engineering first (*Phase 1: Coevon for Engineering*).
Read the full vision, 8-step loop, and 3-space UI north star (*World · Decisions · Evolution*) in **[The Coevon Manifesto](MANIFESTO.md)**.

---

## 🚀 Highlights in v1.3

- **🖥️ The desktop app on macOS and Linux**: a window written for each system, Swift and AppKit on macOS, GTK 4 on Linux, with the same features as on Windows. That includes tasks run by an AI tool in a separate copy, trial copies, one-click undo and boundary tests. Before each run Coevon checks the sandbox on your computer and starts nothing when the check fails.
- **🔎 `coevon trace`** (all platforms): Paste an error, a URL or a stack and the map opens on the code behind it, with a short brief to hand to any AI tool. New in the search, also in the desktop app and MCP: addresses served under a prefix such as `/api/v1`, messages whose names and numbers are filled in at run time, and messages kept in constants.
- **✅ `coevon report`** (all platforms): A plain-language report on any change, whoever made it. Add `--allow` to set the limit, `--test` to run your own test and `--strict` to fail a script or CI job when something is wrong. It also lists the edits the guard blocked, and which of those files are connected to the allowed ones. In the desktop app, one click on the Changes page lets such a file in.
- **📦 One-line install on macOS, Linux and Windows**: `curl … | sh` or `irm … | iex` downloads the release, checks its SHA-256 and installs for the current user. No sudo, Rust or Python needed. macOS (Apple silicon, Intel), Linux (x86_64, arm64) and Windows x64 get the desktop app and the CLI with the bundled code reader.
- **🗺️ `coevon map .`**: From any folder to a drillable map page in your browser in one command, down to functions and calls, in six interface languages. Nothing is written into the repository.
- **🔌 `coevon mcp-config` for Claude Code, Codex and Cursor**: Shows the change, asks, backs up your settings, then connects. `coevon mcp` also works in a repository that has no map yet.
- **🧭 Feature map (desktop app)**: Start from a feature instead of a file. Unlock only what may change, review the scope, and try it in a separate copy.
- **🩺 Project check and Investigate**: Find mismatched requests, routes, fields and translations. Trace a stack, URL or button label to the code, with Git co-change hints on the map.
- **🧪 Generated boundary tests (desktop app)**: Pick a chain and run edge cases for Python, Node.js, C/C++ and Rust in temporary worktrees. Failures show input, expected and actual values on the map.

### Also in Coevon

- **🪶 Lightweight Core by Default + Any Coding Agent**: Open a repo, drill to any function, and click **"Copy for Agent"** to hand a **scoped change order** (`【Scope】` files & functions) to *any* agent (Claude Code, Codex, Cursor). Uncommitted edits light up on the map & exact functions within seconds, split into **In Scope** vs **Out of Scope** on the new **Changes** page. Toggle **More → Extensions → Strict Workflow** anytime for isolated Git worktrees, frozen specs, and formal read-only acceptance.
- **🌐 Multi-Repo System Map & Module Library**: Group multiple repos (local folders or Git URLs, shareable workspace file) into one **System Map**. Automatically infers 6 cross-repo link types from code (HTTP routes ↔ callers, pub/sub topics, IPC channels, `.proto`/shared headers, package deps, CAN/serial frame IDs), traces **cross-repo impact**, and searches/compares modules side-by-side offline.
- **🧩 Multi-Repo Assembly & Adaptation**: Pick proven modules across repos into the **Assembly Tray** (*use as-is*, *adapt*, or *reference only*) to generate a scoped **Assembly Order** — agents only read what's needed and you only review the target modules, with origin commits tracked.
- **🌍 Six-Language UI via Mozilla Fluent**: Switch between Chinese, English, French, Spanish, Russian and Arabic under **More → Language** without a restart (the engine and all three windows read the same `.ftl` files, with CLDR plural rules).

- **⚡ Zero-Model First Map in Seconds (`coevon first-map`)**: Open any unfamiliar codebase and get a complete, drillable, `coevon check`-passing architecture map in **2.8–8.2 seconds** — **no LLM calls, no internet, zero cost**. Powered purely by Rust code facts, directory/call-graph clustering, and real config importers.
- **🔬 Infinite Layered Drill-Down (Map → Stage / Step / Interface → Function → Source)**: Double-click any stage, step, or interface on the map to descend into its functions and inferred call graph, then keep drilling caller/callee layers infinitely with breadcrumb navigation (`Esc` / `Alt+←` back without losing selection or viewport). Smart folding keeps hot utilities (>8 callers) and tests clean, while live halos & green frames highlight the exact function being modified — by Coevon tasks *or* any external agent.
- **✍️ Item-by-Item Agent Map Polish**: Click **"Let Agent Polish"** on a drafted map to have any agent refine business names, descriptions, and stage grouping into `arch-map.update.json` — then accept or reject each change individually with automatic `coevon check` gating.
- **🧭 Human-Centric Control Center**: Per-item acceptance verdicts, planned-vs-changed step comparison, a **"Waiting on You"** decision inbox, one-click **merge revert**, usage & limits tracking, and clean human-readable UI wording throughout.

### Zero-Model First-Map Benchmark (7 Real Codebases, Zero LLM)

| Repository | Language | Source Files | Draft Time | Stages / Steps | Reachable Files | `coevon check` |
| --- | --- | ---: | ---: | ---: | ---: | :---: |
| **rustls** | Rust | 110 | **2.8 s** | 10 / 86 | 82% | ✅ |
| **pip** | Python | 405 | **5.0 s** | 12 / 106 | 78% | ✅ |
| **tokio** | Rust | 573 | **5.1 s** | 10 / 90 | 58% | ✅ |
| **libjpeg-turbo** | C | 231 | **5.5 s** | 12 / 94 | 57% | ✅ |
| **networkx** | Python | 580 | **6.8 s** | 12 / 106 | 44% | ✅ |
| **mitmproxy** | Python | 255 | **8.2 s** | 8 / 72 | 55% | ✅ |
| **Coevon (self)** | Rust / C# / Python | 267 | **4.8 s** | 8 / 72 | 86% | ✅ |

> Background code indexing for drill-down takes **2.0 s** on this repo and **7.9 s** on a **2,611-file** Rust workspace; every drill-down layer after that renders immediately.

---

## ✨ Core Highlights

### 1. 🗺️ Code-Anchored Architecture Navigation, Not Static Diagrams
- **Semantic business layout**: main flows run left-to-right in columns; side stages (watchdogs, timers, storage, hooks) sit cleanly below; execution lanes (threads, ISRs, RTOS tasks, services, plugin hosts) and interface modules (peripherals, DMA, NVIC, databases, APIs, MCP tools) stay crystal clear.
- **Backed by real code facts**: integrates pinned **CBM 0.9.0** call graphs and **clangd** (with real `compile_commands.json` and ARM GCC cross-compiler drivers) to classify every anchor as `verified`, `relocated`, `changed`, `ambiguous`, or `missing`.
- **Auto-import from real project configs**: **STM32CubeMX `.ioc`** (peripherals, pins, DMA, NVIC, FreeRTOS), **VS Code `package.json`**, **browser / Obsidian / Figma `manifest.json`**, **Claude Code plugins** (skills/hooks/MCP), **DeviceTree `.dts/.overlay`**, **`pyproject.toml`**, and **Docker Compose**.
- **Unmapped function triage**: spots newly added or edited functions missing from the map and lets you assign them to a step or explicitly exclude them — preventing architecture rot.

### 2. 🎯 Business Request → Frozen Spec → Multi-Agent Execution
- **Start in plain language**: click **"+ Business Request"** on the map (from selected steps or an empty map) and describe the desired outcome. Review the structured proposal (goals, user flow, acceptance criteria, collapsible technical breakdown) and iterate with versioned feedback.
- **Unified Todo Basket & Pre-Dispatch Final Review**: manual selections and business proposals share one final review sheet showing roles, file globs, models & reasoning effort, dependencies, data-sending boundaries, and live Git/engine/Guard preflight checks. **Confirming freezes everything** (task ID, map revision, prompts, models, scope).
- **Decoupled roles & models**:
  - Works out of the box with **Codex** (engineering/backend/firmware/tests), **Claude Code** (architecture/frontend/map updates/independent read-only review), and **Gemini 4 Neon** (via Antigravity CLI for research, material review, or interrupted-stage handoff).
  - Configure role templates per project — humans always stay in charge of assignments.
- **Stop, resume, or hand off across agents**: hit a rate limit or stop mid-run? Worktrees and stage checkpoints remain intact so you can resume from the exact stage or hand off to another model with full context and prior delivery records.

### 3. 🛡️ Hard Engineering Guardrails (Not "Prompt Wishes")
- **Isolated Git worktrees**: every task branches from a clean Git HEAD; one writer per worktree, conflict-checked parallel execution across independent worktrees.
- **Out-of-bounds edit detection**: compares real Git diffs (adds/edits/deletes/renames/untracked files) against role ownership globs — any violation is flagged red and routed to review.
- **Independent read-only review & bound evidence**:
  - Implementers can never self-approve. Read-only reviewers have query-only access and verify the worktree stays untouched.
  - Bind **JUnit XML** test results (`classname::name`) and **CAN / serial / trace logs** directly to steps and modules; missing, red, or stale evidence cannot be talked past.
- **Claude Proxy Guard & strict env isolation**: on Windows, verifies local proxy & firewall rules before launching Claude Code; on every system, strips external `ANTHROPIC_*` / `CLAUDE_CODE_USE_*` env vars and ignores third-party settings overrides; resolves aliases to exact official models and verifies both request and response models.
- **Zero-config Gemini CLI discovery & hash verification** (Windows only for now): automatically locates `agy.exe` (including cross-drive junctions), disables auto-update during invocation (`AGY_CLI_DISABLE_AUTO_UPDATE=true`) to prevent catalog hangs, and verifies the executable SHA-256 before review.
- **Explicit commit & fast-forward merge**: never runs silent `commit`, `stash`, `reset`, or `rebase`. Inspect stage-by-stage diffs in the widescreen Task Center (or click **Open Worktree in VS Code**), write your commit message, and explicitly confirm ff-only merge. External maps require separate confirmation with automatic backups.

### 4. 🖥️ Three Native Windows × One Rust Core
The desktop app uses three processes: the **window**, the **Rust host** and the **Rust CLI**. The window is written for each system, **WinUI 3 + Win2D** on Windows, **Swift and AppKit** on macOS, **GTK 4 and libadwaita** on Linux. The host and the CLI are the same everywhere.
- **Same features, checked by tests**: [a test](desktop/core/tests/parity.rs) fails when the macOS or Linux window lacks a request or a wording that the Windows one has. [What differs by system](docs/coevon-native-desktop.md#what-differs).
- **Genuine native UI**: Mica/Acrylic on Windows 11, the menu bar and sheets on macOS, header bars and portals on Linux; light/dark themes, 3-tier button hierarchy, **L0 / L1 / L2** progressive disclosure, **73%** reading-area chat pane, full reduced-motion & high-DPI support.
- **Zero duplicated rules, fault-isolated UI**: all dispatch, state machines, SQLite activity ledgers, and credential redaction live in `coevon-host`; a view error is caught and reported without crashing the window.
- **Self-contained, zero runtime setup**: the Windows portable ZIP bundles all required runtimes — **no Python or .NET SDK needed**. Includes `coevon-install.exe` for isolated-folder install, SHA-256 verification, and one-command `rollback`.

### 5. 🔌 Native MCP Server & Offline HTML Export
- **Plug into your favorite AI IDE**: `coevon mcp-config` exposes your live architecture map over standard **MCP stdio** to **Cursor, Claude Code, and Codex** (`where`, `impact`, `owners`, `criteria`, plus `claim`, `progress`, `question`, `proposal`, or `--read-only` for reviewers).
- **One-command offline sharing**: `coevon build --html` exports a standalone, zero-dependency interactive HTML map for anyone on your team.

---

## 🔄 From Plain-Language Request to Safe Merge

```mermaid
flowchart LR
    A["🗺️ Select on Map / Business Request"] --> B["📋 Proposal Review & Feedback"]
    B --> C["🔒 Final Dispatch Review\nFreeze Scope · Roles · Models · Preflight"]
    C --> D["🌿 Isolated Git Worktree\nCodex / Claude / Gemini by Role"]
    D --> E["🔍 Host Audit + Read-Only Review\nGit Diff · Ownership · JUnit/CAN · Anchors"]
    E -->|Reject with Change Order| D
    E -->|Approve & Sign Receipt| F["✅ Human Review & Explicit FF-Merge"]
```

---

## 📸 Demos & Screenshots

- **Live Interactive HTML Demo (Zero Install, Any OS)**: Open [rockpunkgod.github.io/coevon](https://rockpunkgod.github.io/coevon/) directly in any browser (macOS / Linux / Windows) to explore Coevon's own 14-stage, 62-step architecture map, drill into steps, and trace upstream/downstream impact.
- **v1.3 Film**: At the top of this README. The earlier [Windows desktop walkthrough](https://github.com/user-attachments/assets/72c7f2d2-0ae1-48fd-9e57-01f8b3dfb221) is still available.

| Architecture Map & Live Task Overlay | Business Proposal & Chat |
| :---: | :---: |
| ![Live Map](docs/assets/run-map-wide.png) | ![Business Proposal](docs/assets/plan.png) |
| **Final Dispatch Review (Roles · Scope · Preflight)** | **Widescreen Task Center (Dark Mode)** |
| ![Final Review](docs/assets/review-checked.png) | ![Task Center Dark](docs/assets/accepted.png) |
| **Out-of-Bounds Detection & Evidence Audit** | **Unmapped Function Triage & Explicit Merge** |
| ![Out of Bounds](docs/assets/violation.png) | ![Explicit Merge](docs/assets/merge-ready.png) |

---

## ⚡ Real-World Benchmarks

All numbers measured on the same Windows 11 x64 machine (honest methodology, no cherry-picking):

### CLI Query Latency (Rust Release vs Legacy Python)

| Dataset | Command | Legacy Python (Median) | **Coevon v1.0 Rust (Median)** | Speedup |
| --- | --- | ---: | ---: | ---: |
| Repo map (19 nodes / 6 stages) | `where` | 2,356.7 ms | **29.4 ms** | **~80×** |
| Repo map (19 nodes / 6 stages) | `impact` | 2,271.5 ms | **23.8 ms** | **~95×** |
| Synthetic large (100 nodes) | `impact` | 270.1 ms | **38.1 ms** | **~7.1×** |
| Synthetic XL (1,000 nodes / 50 stages) | `where` | 963.9 ms | **117.9 ms** | **~8.2×** |
| Synthetic XL (1,000 nodes / 50 stages) | `impact` | 609.5 ms | **48.6 ms** | **~12.5×** |

### Desktop Canvas Frame Intervals & Resource Usage (Alternating Real-Window A/B)

| Scenario (Nodes / Monitor) | p95 (v1.0 / Legacy) | p99 (v1.0 / Legacy) | >25 ms Spikes (v1.0 / Legacy) |
| --- | ---: | ---: | ---: |
| 19 nodes (240 Hz display) | **8.33 ms** / 8.34 ms | **12.5 ms** / 16.7 ms | **0** / 0–2 |
| 100 nodes (75 Hz display) | **8.35 ms** / 8.35 ms | **8.4 ms** / 12.5 ms | **0–2** / 0 |
| 1,000 nodes (240 Hz display) | **8.33 ms** / 12.50 ms | **8.3 ms** / 20.8 ms | **0–2** / 14 |
| 1,000 nodes (75 Hz display) | **8.34 ms** / 8.40 ms | **8.4 ms** / 16.7 ms | **0–1** / 14–16 |

- **Smooth even at 1,000 nodes**: full **15%–250%** zoom (pixel-verified across 118 zoom levels with automatic draw-error recovery), **8.3–8.4 ms** p95/p99 on 1,000-node graphs, cutting >25 ms stutters by an order of magnitude.
- **Zero-focus-stealing background Git**: internal Git subprocesses use `CREATE_NO_WINDOW`, cutting external-map apply time from **35.26 s down to 2.40–2.49 s (~14× faster)** without ever popping console windows.
- **True zero idle**: undisturbed graph window uses **0 Mcycles and 0 redraws** over 10 s on app threads; Rust host polls map metadata every 0.65 s (~**0.04%** of one core); clean shutdown + host teardown in ~**155 ms**.

---

## 🧩 Built For

- **Web / Backend / Microservices**: map API routes, queues, databases, external services, and frontend/backend ownership.
- **Desktop Apps & IDE / Browser Plugins**: auto-import VS Code `package.json`, browser/Figma/Obsidian `manifest.json`, Claude Code plugins, and MCP tools.
- **Embedded Firmware (Bare-Metal / RTOS / Embedded Linux)**: import STM32CubeMX `.ioc` and DeviceTree `.dts/.overlay`, trace pin → peripheral → DMA/IRQ → control task → bus output (CAN/UART/SPI), bind `clangd` cross-compile databases and CAN/serial captures.

---

## 🏗️ Architecture

```text
Coevon v1.3
├── coevon-desktop       # The window, one for each system
│   ├── win/             # Windows: WinUI 3 + Win2D, C#
│   ├── desktop/mac/     # macOS: AppKit, Swift
│   └── desktop/gnome/   # Linux: GTK 4 + libadwaita, Rust (with desktop/core/)
├── coevon-host          # Rust host (JSONL stdio, todos, final review, task state machine, redaction)
├── coevon               # Rust CLI + MCP stdio server (map engine, where/impact, anchors, facts)
└── crates/
    ├── archmap-core      # Schema 2 semantic graph, stable IDs, anchor drift, TeamRun & ownership
    ├── archmap-infra     # FactProvider (CBM 0.9.0 / clangd), Git, SQLite ledger, agent adapters
    ├── archmap-runtime   # RunCoordinator orchestration, isolated worktrees, receipts & explicit merge
    ├── archmap-cli       # CLI commands, JSON errors, exit codes & MCP stdio
    ├── archmap-host      # Desktop host protocol & state projection
    └── archmap-install   # Isolated-folder installer, SHA-256 verification & instant rollback
```

---

## 🚀 Quick Start

### One-line install (macOS, Linux, Windows)

Every package contains the desktop app, the CLI and the code reader. On a Mac, open Coevon from `~/Applications`; on Linux and Windows, from the applications menu.

macOS and Linux (no sudo; installs into `~/.local`):

```sh
curl -fsSL https://rockpunkgod.github.io/coevon/install.sh | sh
```

Windows, in PowerShell:

```powershell
irm https://rockpunkgod.github.io/coevon/install.ps1 | iex
```

Then, in any repository:

```sh
coevon map .        # draw this repository and open the drillable map in your browser
coevon .            # the same, shorter
coevon trace "error or URL"    # open the map on the code behind a problem
coevon report       # after a change: what it did, what it affects, if it kept to the limit
coevon mcp-config   # connect Claude Code, Codex and Cursor
```

The installers check published SHA-256 digests before replacing an installation. To upgrade, run the same line again. To uninstall:

```sh
curl -fsSL https://rockpunkgod.github.io/coevon/install.sh | sh -s -- --uninstall
```

```powershell
& ([scriptblock]::Create((irm https://rockpunkgod.github.io/coevon/install.ps1))) -Uninstall
```

For offline installs, file locations and options, see [UNIX.md](packaging/unix/UNIX.md) (macOS, Linux) and [OFFLINE.md](packaging/windows/OFFLINE.md) (Windows).

Or choose another path for your setup:

### Option 1: Windows Desktop App (Zero Prerequisites — Recommended)

[`Coevon-1.4.1-windows-x86_64.zip`](https://github.com/rockpunkgod/coevon/releases/download/v1.4.1/Coevon-1.4.1-windows-x86_64.zip) · [SHA-256](https://github.com/rockpunkgod/coevon/releases/download/v1.4.1/Coevon-1.4.1-windows-x86_64.zip.sha256) · [OFFLINE.md](packaging/windows/OFFLINE.md)

```powershell
# 1. Install to an isolated folder (omit --root for the default directory)
.\coevon-install.exe --root D:\Program\Coevon install

# 2. Verify SHA-256 integrity of every installed file
& 'D:\Program\Coevon\Coevon.exe' verify

# 3. Set the source directory, generate a map and open it
$project = 'D:/Projects/my-app'
& 'D:\Program\Coevon\Coevon.exe' launch --cli -- --repo $project first-map --out my-app.json
& 'D:\Program\Coevon\Coevon.exe' launch --cli -- --repo $project --map my-app.json open
```

> Want to try Coevon on **itself** first? Clone this repo and run:
> ```powershell
> & 'D:\Program\Coevon\Coevon.exe' launch --cli -- --map .\docs\arch-map.json open
> ```
> Need to revert after an upgrade? One command rolls back safely:
> ```powershell
> & 'D:\Program\Coevon\Coevon.exe' rollback
> ```

### Option 2. Build the Rust CLI on Windows x64

The release ZIP includes the pinned CBM 0.9.0 reader. To generate a new function map with a locally built CLI, point `COEVON_CBM` at the reader in the extracted ZIP. Set the paths below to the extracted folder and the project you want to explore. Git is required for a Git checkout. A standalone source folder works without Git.

```powershell
git clone https://github.com/rockpunkgod/coevon.git
cd coevon
cargo build --release --locked -p archmap-cli
$env:COEVON_CBM = 'D:/Downloads/Coevon/payload/tools/cbm-0.9.0/codebase-memory-mcp.exe'
$project = 'D:/Projects/my-app'
./target/release/coevon.exe --repo $project first-map --out my-app.json
./target/release/coevon.exe --repo $project --map my-app.json build --html
```

To build the CLI, the host and the window on macOS or Linux, see [Build from source](docs/coevon-native-desktop.md#build-from-source).

Open the generated `my-app.html` in any browser — or try Coevon's live pre-built interactive demo at [rockpunkgod.github.io/coevon](https://rockpunkgod.github.io/coevon/).

#### Exploring a Linux kernel checkout

Run these commands in PowerShell from a separate output directory with the CLI on your PATH. The overview groups the source tree by subsystem. Its links show literal Kbuild directory rules. Select a smaller directory for a function map with calls and callbacks.

```powershell
coevon --repo D:/src/linux first-map --out linux.json
coevon --repo D:/src/linux first-map --root net/ipv4 --out ipv4.json
coevon --repo D:/src/linux first-map --root kernel/sched --out sched.json
coevon --map linux.json build --html --submap ipv4.json --submap sched.json
```

Open `linux.html` to browse the file tree and both embedded maps offline. Each child map must point to a distinct directory within the same checkout. In the desktop app, open a directory from the overview to generate its own map. Large kernel directories stay in overview mode until you select a smaller scope.

In the `net/ipv4` map, indirect route transfers are possible destinations. Coverage counts each source file once. The `draft.coverage` section separates files listed in steps, files reached by direct calls, files without an indexed function and files still outside the map.

### Option 3: Essential CLI Commands

| Command | Description |
| --- | --- |
| `coevon first-map --root src --out docs/arch-map.json` | Draft a complete, `check`-passing architecture map in seconds (zero LLM, offline) |
| `coevon build --html` | Validate the map and export a zero-dependency interactive HTML viewer |
| `coevon where A1 usart3` | Show role, code bindings, state, timing, and neighbors for a step or module |
| `coevon impact A1 [--up]` | Trace downstream blast radius (`--up` for upstream dependencies) |
| `coevon touched [--since BASE]` | Diff against Git to list impacted steps and newly unmapped functions |
| `coevon anchors status` | Verify all Schema 2 code anchors via CBM 0.9.0 / clangd |
| `coevon mcp-config --agent Codex --read-only` | Print ready-to-paste MCP server configuration for Cursor / Claude Code / Codex |
| `coevon worktask board` | View project task ledger, stages, and acceptance status |
| `coevon import-junit --file results.xml` | Import JUnit XML test results bound to steps |
| `coevon attach-evidence --module can1 --format CAN --file capture.log` | Attach hardware/protocol capture evidence to an interface module |

---

## 🔌 Native MCP Integration (Cursor / Claude Code / Codex)

```json
{
  "mcpServers": {
    "coevon": {
      "command": "D:/Program/Coevon/Coevon.exe",
      "args": ["launch", "--cli", "--",
        "--map", "D:/Projects/my-app/docs/arch-map.json",
        "--repo", "D:/Projects/my-app",
        "mcp",
        "--agent", "Codex",
        "--read-only"
      ]
    }
  }
}
```

- **Read-only (`--read-only`)**: exposes `where`, `impact`, `owners`, `criteria` for safe exploration and independent review.
- **Collaborative mode**: adds `claim`, `progress`, `question`, `proposal`, recording signed events into the local SQLite ledger and overlaying live status on the desktop map.

---

## 🧪 Verification & Honest Boundaries

We believe in reproducible engineering evidence over inflated claims:

- **Verified gates**:
  - **14** code & legacy parity gates passing (`cargo fmt`, `clippy -D warnings`, **79** Rust tests, **50** legacy Python contract tests, real Git worktrees, CBM 0.9.0 facts, `agy.exe` discovery/hash check, offline Claude isolation).
  - **27 suites (240+ checks)** real Windows UI automation checks passing (task runs, out-of-bounds blocking, explicit merge, unmapped function triage, 15%–250% zoom, motion/reduced-motion, halo, Claude/Gemini catalogs, idle CPU, host reconnect).
  - **Install, upgrade & rollback rehearsals** passing with file-by-file integrity verification.
- **Known boundaries**:
  - Start in an isolated folder on a project copy; Codex live business-request planning is verified end-to-end, while full live-model dispatch→merge and Claude online replies are still undergoing live integration testing.
  - Animations follow the system's settings by default and can be toggled specifically for Coevon under **More → Motion**.
  - The macOS and Linux windows were gone through page by page with sample data. Replies from a real, signed-in AI account have not been tested there yet.
  - Portable release packages are not yet code-signed, and the Mac app is not notarized; Windows High Contrast themes are not yet covered.

---

## 📚 Documentation & Community

- **[The Coevon Manifesto (Shared Model Interaction / SMI)](MANIFESTO.md)** · [中文宣言](docs/MANIFESTO.zh-CN.md)
- **Help wanted, no Rust or Swift needed:** [run one real task on a Mac or Linux and tell us how it went](docs/real-run.md). [Issue 10](https://github.com/rockpunkgod/coevon/issues/10) lists the systems still wanted
- [Contributing Guide (CONTRIBUTING.md)](CONTRIBUTING.md) · [中文贡献指南](CONTRIBUTING.zh-CN.md) · [Security Policy](SECURITY.md)
- [Live Interactive HTML Demo (Coevon's Own Map)](https://rockpunkgod.github.io/coevon/)
- [Map Schema & Agent Skill Guide (SKILL.md)](SKILL.md)
- [What is new in v1.4.1](docs/releases/v1.4.1.md)
- [v1.0 Rust Edition Architecture & Design Spec](docs/v3.1-rust-edition.md)
- [Windows Parallel Install, Migration & Rollback Guide](migration/WINDOWS-MIGRATION.md)
- [Schema 2 Code Anchors](docs/schema2-anchors.md) · [Fact Layer Spec](docs/fact-layer.md)
- [Claude Proxy Guard Setup](guard/README.md)

---

## 📄 License

Licensed under the [Apache License 2.0](LICENSE). Bundled third-party components and runtimes in release packages remain subject to their respective licenses.

---

## ⭐ Star History

<a href="https://www.star-history.com/#rockpunkgod/coevon&Date">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=rockpunkgod/coevon&type=Date&theme=dark" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=rockpunkgod/coevon&type=Date" />
   <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=rockpunkgod/coevon&type=Date" />
 </picture>
</a>

---

<div align="center">

### ⭐ Find Coevon Useful? Give It a Star!

If you're tired of AI agents losing architectural context or editing out-of-scope files, **star this repo** to follow Coevon's evolution — and open an issue to share your stack (Web / Embedded / Plugins) and multi-agent workflow!

</div>
