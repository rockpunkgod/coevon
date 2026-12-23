// What goes with a message, what else could, and who answers.

import CoevonCore

@MainActor enum ChatContext {
    /// Shown between the conversation and what is being written.
    static func around(_ c: ChatState) -> [Item] {
        var out: [Item] = []
        if c.feedbackTo != nil {
            out.append(Item("feedback", version()) {
                let cancel = Kit.ghost("", tr("chat-cancel-feedback")) { app.send("chatFeedback", ["index": nil]) }
                return Kit.split(Kit.tone("accent", tr("chat-revising-current-plan-write")), cancel)
            })
        }
        let more = app.sel.filter { !c.steps.contains($0) }
        let label = more.isEmpty ? nil : app.data?.label(more)
        if !c.steps.isEmpty || !c.files.isEmpty || label != nil {
            out.append(Item("chips", version(c.steps, c.files, more)) { chips(c, more, label) })
        }
        if let p = c.context?.problem.filled {
            out.append(Item("problem", version(p)) { Kit.tone("danger", p).selectable() })
        }
        return out
    }
    private static func chips(_ c: ChatState, _ more: [String], _ label: String?) -> View {
        func chip(_ icon: String, _ words: String, _ name: String, _ act: @escaping () -> Void) -> Button {
            let b = Button().wear("pill-tag")
            b.child = row(4, Kit.quietIcon(icon, 12), Kit.text(words).oneLine().most(chars: 26))
            b.whenClicked(act)
            return b.named(name).tipped(name)
        }
        let steps = c.steps.map { s in
            chip("xmark", s, tr("chat-remove-from-context", ["step": s])) { app.send("chatContext", ["removeStep": .string(s)]) }
        }
        let files = c.files.map { f in
            chip("xmark", f, tr("chat-remove-file", ["file": f])) { app.send("chatContext", ["removeFile": .string(f)]) }
        }
        let add = label.map { label in
            chip("plus", label, tr("chat-add-selected-steps-context")) {
                go { for id in more { guard await app.ask("chatContext", ["addStep": .string(id)]) else { return } } }
            }
        }
        return wrap(steps, files, add)
    }

    private static func label(_ kind: String) -> String {
        let known = [
            "step": "library-kind-step", "neighbor": "chat-neighbors", "criteria": "details-acceptance-criteria",
            "decision": "chat-past-decisions", "file": "chat-file",
        ]
        return tr(known[kind] ?? "chat-other")
    }
    /// Everything the agent will get with the next message.
    static func scope(_ c: ChatState) -> View {
        let provider = c.provider.filled ?? "codex"
        let who = Kit.provider(provider)
        let seesRepo = (c.context?.access ?? (provider == "codex" ? "repo" : "")) == "repo"
        let all = col(
            8, Kit.strong(tr("chat-what-agent-gets-time")),
            seesRepo ? Kit.tone("warn", tr("chat-gets-what-s-listed", ["who": who])) : Kit.hint(tr("chat-gets-only-what-s", ["who": who])))
        if let p = c.context {
            for i in p.items {
                let what = wrap(
                    i.secret ? Kit.pill("danger", tr("chat-looks-like-secret")) : nil, Kit.hint(label(i.kind)).oneLine(),
                    Kit.text(i.label))
                all.add(Kit.split(what, Kit.hint(size(i.bytes)).oneLine()))
            }
            if p.items.isEmpty { all.add(Kit.hint(tr("chat-no-steps-or-files"))) }
            all.add(Kit.hint(tr("chat-in-all-limit-over", ["size": size(p.total), "size2": size(p.limit)])))
            if let problem = p.problem.filled { all.add(Kit.tone("danger", problem).selectable()) }
        } else {
            all.add(Kit.hint(tr("chat-once-you-pick-steps")))
        }
        all.add(Kit.hint(tr("chat-message-body-draft-last")))
        return all
    }

    static func settings(_ c: ChatState) -> [Item] {
        [Item("settings", version(c.provider, c.model, c.models, c.effort, c.efforts, c.catalog, c.catalogBusy)) {
            let provider = Forms.pick(tr("chat-read-only-agent"), Choices.named(Choices.agents), c.provider) {
                app.send("setChat", ["provider": .string($0)])
            }
            let model = Forms.model(tr("chat-model"), c.model, c.models) { v in
                if v.isEmpty || v == c.model { return !v.isEmpty }
                return await app.ask("setChat", ["model": .string(v)])
            }
            let efforts = c.efforts.contains(c.effort) ? c.efforts : [c.effort] + c.efforts
            let effort = Forms.pick(tr("tasks-reasoning-effort"), Choices.named(efforts), c.effort) {
                app.send("setChat", ["effort": .string($0)])
            }
            let reload = Kit.slow(.ghost, "arrow.clockwise", tr("chat-refresh-models")) { await app.ask("refreshModels") }
            return col(12, provider, model, effort, Kit.split(Kit.hint(c.catalog), reload.sensitive(!c.catalogBusy)))
        }]
    }
}
