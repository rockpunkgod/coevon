# The Coevon Manifesto

**English** · [简体中文](docs/MANIFESTO.zh-CN.md)

> **Coevon** — *A shared world for human and AI.*  
> Inspired by *Co-evolution*: humans, AI, and the systems they create together continuously collaborating, understanding, and evolving.

---

## 1. Ultimate Goal: Shared Model Interaction (SMI)

Coevon is not just another developer utility — it is a proving ground for a new human–computer interaction paradigm: **Shared Model Interaction (SMI)**.

Our goal is a persistent, intelligible, operable, and verifiable digital workspace where humans and multiple AI agents no longer rely primarily on prose chat to pass context back and forth, but instead think, decide, execute, and create around **one shared system model**.

In this workspace:
- **Humans** express goals, value judgments, and creative intent.
- **AI** handles analysis, planning, synthesis, and execution.
- **The system** maintains shared state, permission boundaries, and verifiable evidence.

Ultimately, people should neither have to master arcane tool clicks nor write marathon prompts to steer AI — they should directly express how they want the shared world to change.

---

## 2. Why a New Interaction Paradigm?

| Paradigm | Interaction Mode | Core Unit |
| --- | --- | --- |
| **CLI** | Command-line interaction — humans learn the machine's language | `Command` |
| **GUI** | Graphical interaction — humans directly manipulate digital objects | `Object` |
| **Chat** | Natural-language interaction — humans describe needs in prose | `Prompt` |
| **Agent** | Goal-delegated interaction — humans delegate tasks to agents | `Goal` |
| **SMI (Coevon)** | **Shared Model Interaction — humans & AI co-evolve one shared system** | **`Intent + Shared Model`** |

The breakthrough of the GUI was that you no longer had to *describe* a file — you could simply **point at it**.

Yet in the AI era, we regressed into describing everything in prose all over again: which repo we're in, what the architecture looks like, what we want changed, what happened before, what must not be touched, and what "done" means. All of that already belongs in the workspace itself.

Coevon unites the **object-level directness of GUI**, the **semantic understanding of LLMs**, and the **execution power of coding agents** on top of a persistent shared model.

---

## 3. Seven Core Interaction Principles

| Principle | Meaning |
| --- | --- |
| **Point, not describe** | Select the target object directly on the shared model |
| **Intent, not instruction** | Express the desired outcome, not step-by-step micro-operations |
| **State, not transcripts** | Ground collaboration in live system state, not scrolling chat logs |
| **Preview, not speculate** | Show expected changes, blast radius, and trade-offs before execution |
| **Decide, not micromanage** | Humans own key decisions, boundaries, and approvals |
| **Evidence, not claims** | Verify AI output with real diffs, tests, and anchored artifacts |
| **Evolve, not reset** | Every collaboration compounds into durable project memory |

---

## 4. A Workspace More Durable Than Any Single Model

Coevon does not need to own a foundation model. It owns something far more durable: **the shared environment where humans and AI work together**.

When one model is replaced by another, project knowledge does not vanish. When a chat thread is cleared, architectural decisions remain intact. When one agent hits a rate limit or exits, another agent can resume cleanly within explicit scope and evidence boundaries.

---

## 5. The Eight-Step Collaboration Loop

Every formal collaboration in Coevon follows an end-to-end loop that updates both the artifact *and* the shared understanding:

1. **Perceive** — Humans and AI inspect the real, current state of the system together.
2. **Select** — The human points directly to the object(s) to understand or change.
3. **Intent** — Express the desired outcome (text, voice, gesture, or direct property edit).
4. **Propose** — AI presents expected changes, blast radius, alternatives, and uncertainties.
5. **Decide** — The human confirms goals, scope boundaries, permissions, and key trade-offs.
6. **Act** — AI and humans execute within explicit ownership and isolation boundaries.
7. **Verify** — The system checks actual outputs against original intent and acceptance evidence.
8. **Evolve** — Update the shared model, decisions, drift checks, and long-term project memory.

---

## 6. Seven Core Engines (Built Incrementally from v1.0)

| Engine | Role | Grounded in Coevon v1.0 Today |
| --- | --- | --- |
| **Shared Model** | Persistent, code-anchored system model | Schema 2 graph, architecture map, code anchors |
| **Context Engine** | Deterministic, low-latency ground truth | Rust code facts, CBM 0.9.0, clangd, MCP stdio |
| **Intent Engine** | Plain-language intent to structured proposals | Business Request & scoped change orders |
| **Decision Engine** | Human approvals, trade-offs & authorization | Final dispatch review, "Waiting on You" inbox |
| **Execution Engine** | Human + multi-agent orchestration | Isolated Git worktrees, TeamRun, agent handoff |
| **Evidence Engine** | Verifiable proof & audit trails | Git diffs, out-of-bounds checks, JUnit/CAN receipts |
| **Evolution Engine** | Durable memory & drift detection | Task ledger, unmapped triage, anchor drift checks |

---

## 7. Interface North Star: Three Core Spaces

Coevon's interface is converging toward three focused spaces, with chat serving as a ubiquitous *assistant* across all three rather than the primary canvas:

1. **World** — Visual representation of work objects, relationships, system structure, and live state. The shared canvas for humans and AI.
2. **Decisions** — A unified place for proposals, scope/permission changes, design trade-offs, risks, and delivery approvals.
3. **Evolution** — How the system changed, why decisions were made, and the real evidence verifying each milestone.

---

## 8. Roadmap: Prove the Paradigm First

Software engineering is only the first domain for SMI (future domains include electronics/hardware, video production, research, and organizational workflows) — **but discipline comes first**:

1. **Phase 1 — Coevon for Engineering *(Current)***: Prove SMI in real software engineering workflows — measurable reductions in communication overhead, blast-radius surprises, and out-of-scope edits.
2. **Phase 2 — Coevon Workspace**: Decouple shared state, intent, decisions, and evidence from software-specific schemas.
3. **Phase 3 — Coevon Platform**: Support additional domains (embedded/hardware, media pipelines, research) via domain adapters.
4. **Phase 4 — Coevon Ecosystem**: Open shared models, views, and AI capability extensions to third-party builders.
5. **Phase 5 — Coevon**: A universal interaction layer for humans and AI co-evolving complex digital systems.

> **Prove the paradigm first. Expand it second.**

---

## 9. The Coevon Manifesto

We believe the next defining shift in human–AI interaction is neither slightly more natural chat nor purely autonomous agents.

It is a world that humans and artificial intelligence can truly **share** — a world that is intelligible, operable, and continuously evolving.

Humans should not have to repeatedly explain facts that already exist, micromanage every execution step, or judge the quality of work on AI promises alone.

Humans should focus on **intent, value, creation, and judgment**.  
AI should focus on **understanding, analysis, planning, and execution**.  
Technology should give both **shared cognition, clear boundaries, and verifiable outcomes**.

Every collaboration should change the world — and deepen our shared understanding of it.

**Understand together. Create together. Evolve together.**
