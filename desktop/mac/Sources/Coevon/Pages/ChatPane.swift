// The conversation about the project: a question, a plan or a requirement, read-only. What is sent is shown before it goes.

import AppKit
import CoevonCore

@MainActor final class ChatPane {
    private static let modes = [("Ask", "chat-ask"), ("Plan", "chat-technical-plan"), ("Business", "chat-requirement")]
    /// The conversation in view.
    private struct Shown: Equatable {
        var project: String?
        var mode: String
        var history: Bool
        var page: Int
    }

    let root: View
    private let modes = ChatPane.modes.map { _ in Toggle() }
    private let history = Toggle().wear("flat")
    private let fresh = ChatPane.plain("pencil")
    private let turns = Keyed(20)
    private let scroll: Scroller
    private let empty = Keyed()
    private let pager = Keyed()
    private let around = Keyed(4)
    private let input = Area(placeholder: " ", least: 40, most: 160)
    private let file = ChatPane.plain("paperclip")
    private let commands = ChatPane.plain("terminal")
    private let scope = ChatPane.plain("info.circle")
    private let model = Button().wear("flat").align(.start).grow()
    private let modelName = Kit.hint("").oneLine()
    private let sendButton = Button()
    private let stopButton = Button()
    private lazy var draftSoon = Delay(500) { [weak self] in self?.saveDraft() }
    /// The model's settings, while they are open.
    private weak var settings: Keyed?
    private var live: ChatTurnView.Live?
    /// How the tasks of each plan stood when they were last drawn.
    private var stood: [Int: String] = [:]
    private var saved = ""
    private var project: String?
    private var shown: Shown?
    private var wasLive = false
    private var isFilling = false
    private var follows = true
    private var jumps = false
    private var isSending = false

    private static func plain(_ icon: String) -> Button {
        let b = Button().wear("flat")
        b.say(icon, "")
        return b
    }
    private var state: ChatState? { app.host.chat }

    init() {
        let tabs = row(0, modes).wear("linked").align(.start)
        let head = Kit.split(tabs, row(0, history, fresh)).margin(8, 12, 4)
        scroll = Kit.scroll(turns.root.margin(8, 14, 14))
        empty.root.align(nil, .center).margin(0, 24, 0)
        empty.root.takesClicks = false
        let over = Overlay()
        over.add(scroll)
        over.add(empty.root)
        let buttons = row(2, file, commands, model, scope, stopButton, sendButton)
        let composer = col(6, around.root, input, buttons).wear("composer").margin(4, 10, 10)
        root = col(0, head, over.growDown(), pager.root, composer)
        model.child = modelName

        for (b, m) in zip(modes, Self.modes) {
            if b !== modes[0] { b.join(modes[0]) }
            b.whenToggled { [weak self, weak b] in
                guard let self, b?.isOn == true, !isFilling, let c = state, c.mode != m.0 else { return }
                app.send("setChat", ["mode": .string(m.0)])
            }
        }
        history.say("clock.arrow.circlepath", "")
        history.whenToggled { [weak self] in
            if let self, !isFilling { app.send("setChat", ["history": .bool(history.isOn)]) }
        }
        fresh.whenClicked { [weak self] in self?.startNew() }
        scroll.onScrolled { [weak self] in
            guard let self else { return }
            let (top, page, all) = scroll.position
            follows = all - page - top < 24
        }
        turns.root.onSize { [weak self] _ in later { self?.settle() } }
        input.onChange { [weak self] in
            guard let self else { return }
            if !isFilling { draftSoon.restart() }
            showSend()
        }
        input.view.onLeave { [weak self] in self?.saveDraft() }
        input.view.onOrder { [weak self] what in
            // Return writes a new line here and sends with the command key, which the menu bar does not take.
            guard what == #selector(NSResponder.insertNewline(_:)), NSEvent.modifierFlags.contains(.command) else { return false }
            self?.submit()
            return true
        }
        file.whenClicked { [weak self] in self?.showFiles() }
        commands.whenClicked { [weak self] in self?.showCommands() }
        scope.whenClicked { [weak self] in self?.showScope() }
        model.whenClicked { [weak self] in self?.showModel() }
        sendButton.whenClicked { [weak self] in self?.submit() }
        stopButton.whenClicked { app.send("stopChat") }
    }

    func refresh() {
        sayFrame()
        let isOn = app.host.isConnected && state != nil
        for v in [input.view, history, model] + modes as [View] { v.isSensitive = isOn }
        guard let c = state else {
            (shown, live) = (nil, nil)
            turns.clear()
            return showSend()
        }
        fill(c)
        say(model: c)
        around.show(ChatContext.around(c))
        settings?.show(ChatContext.settings(c))
        show(turnsOf: c)
        showSend()
    }
    private func fill(_ c: ChatState) {
        isFilling = true
        defer { isFilling = false }
        modes[2].isVisible = app.isStrict
        for (b, m) in zip(modes, Self.modes) { b.isOn = m.0 == c.mode }
        history.isOn = c.history
        let opened = app.project?.map
        let isOther = project != opened
        project = opened
        // What is being typed wins over an older draft that comes back.
        if isOther || c.draft != saved && input.text == saved { input.text = c.draft }
        if isOther || input.text == c.draft { saved = c.draft }
        let words = ["Ask": "chat-ask-about-project-answers", "Plan": "chat-say-how-you-d"][c.mode] ?? "chat-in-your-own-words"
        input.view.placeholder = tr(c.feedbackTo == nil ? words : "chat-say-how-plan-should")
    }
    private func sayFrame() {
        for (b, m) in zip(modes, Self.modes) { b.label = tr(m.1) }
        for (b, id) in [
            (history, "chat-show-every-conversation-in"), (fresh, "chat-new-conversation"), (file, "chat-add-project-file-or"),
            (commands, "chat-open-commands-or-type"),
        ] { b.named(tr(id)).tipped(tr(id)) }
        input.view.call(tr("chat-message-draft"))
        scroll.call(tr("chat-conversation"))
        sendButton.say("paperplane.fill", tr("chat-send"))
        sendButton.tip = tr("chat-send-read-only-ctrl")
    }
    private func say(model c: ChatState) {
        let effort = c.effort.isEmpty
            ? tr("chat-default-reasoning-effort") : tr("model-effort-phrase", ["name": Kit.effortName(c.effort).lowercased()])
        let full = tr("chat-text", [
            "providerName": c.providerName, "c": c.model.filled ?? tr("chat-choose-model-2"), "effortName": effort,
        ])
        if c.model.isEmpty {
            modelName.text = tr("chat-choose-model", ["providerName": data(c.providerName), "effortName": Kit.effortName(c.effort)])
        } else {
            let isNamed = c.model.lowercased().hasPrefix(c.providerName.lowercased() + "-")
            modelName.text = "\(data(isNamed ? c.model : "\(c.providerName) \(c.model)")) · \(Kit.effortName(c.effort))"
        }
        model.named(tr("chat-model-settings", ["full": full])).tipped(tr("chat-choose-read-only-agent"))
        let what = c.context.map { tr("chat-what-agent-gets-time-2", ["count": $0.items.count, "size": size($0.total)]) }
            ?? tr("chat-what-agent-gets-time")
        scope.named(what).tipped(what)
    }

    /// New words of a reply come in many times a second, and nothing else on screen depends on them.
    func changed() { if let live, let now = state?.live { live.show(now) } }
    func selectionChanged() { if let c = state { around.show(ChatContext.around(c)) } }
    func focusInput() { later { [input] in input.view.focus() } }

    // MARK: Sending

    var hasDraft: Bool { isSending || !input.text.isEmpty }
    func saveDraft() {
        draftSoon.stop()
        let text = input.text
        if state == nil || text == saved || !app.host.isConnected || isSending { return }
        saved = text
        app.send("chatDraft", ["text": .string(text)])
    }
    private func showSend() {
        let live = state?.live
        let isReady = live == nil && !isSending && !input.trimmed.isEmpty && app.host.isConnected
            && (state?.context?.problem ?? "").isEmpty
        sendButton.isVisible = live == nil
        sendButton.isSensitive = isReady
        sendButton.set("suggested-action", isReady)
        stopButton.isVisible = live != nil
        stopButton.isSensitive = live?.stopping != true
        stopButton.say("stop.fill", tr(live?.stopping == true ? "tasks-stopping" : "chat-stop"))
    }
    private func submit() {
        let text = input.text
        guard let c = state, c.live == nil, !isSending, !text.isBlank else { return }
        isSending = true
        follows = true
        draftSoon.stop()
        showSend()
        go { [self] in
            if await deliver(c.mode, text), input.text == text {
                saved = ""
                isFilling = true
                input.text = ""
                isFilling = false
            }
            isSending = false
            showSend()
        }
    }
    private func deliver(_ mode: String, _ text: String) async -> Bool {
        if saved != text {
            guard await app.ask("chatDraft", ["text": .string(text)]) else { return false }
            saved = text
        }
        let context = state?.context ?? ContextPreview()
        if context.problem?.isEmpty == false { return false }
        let secrets = context.items.filter(\.secret).map(\.label).reduce(into: [String]()) { if !$0.contains($1) { $0.append($1) } }
        var request: JSON = ["mode": .string(mode), "text": .string(text)]
        if !secrets.isEmpty {
            let isSure = await app.confirm(
                tr("chat-attachment-looks-like-holds"), tr("chat-has-what-looks-like", ["join": joined(secrets)]),
                tr("chat-send-anyway"))
            if !isSure { return false }
            request["allowSecrets"] = true
        }
        return await app.ask("sendChat", request)
    }
    private func startNew() {
        go { [self] in
            if state?.live != nil {
                let isSure = await app.confirm(
                    tr("chat-start-new-conversation"), tr("chat-reply-being-written-will"), tr("chat-stop-start"))
                if !isSure { return }
            }
            await app.ask("newChat")
            focusInput()
        }
    }

    // MARK: What opens above the input

    private func showScope() {
        guard let c = state else { return }
        let content = ChatContext.scope(c)
        content.least.width = 360
        Kit.popover(scope, content).mostTall = 480
    }
    private func showFiles() {
        let known = app.data.map { d in
            Set((d.nodes.map(\.id) + d.modules.map(\.id)).flatMap(d.code(of:)).map { splitAnchor($0).file }).sorted()
        } ?? []
        let e = Field(placeholder: tr("chat-path-within-project"))
        e.call(tr("chat-project-file"))
        let list = col(0)
        list.least.width = 320
        let p = Kit.popover(file, col(8, Kit.hint(tr("chat-pick-file-map-knows")), e, list))
        let add = { [weak self, weak p] (file: String) in
            if file.isBlank { return }
            go {
                guard await app.ask("chatContext", ["addFile": .string(file.trimmed)]) else { return }
                p?.popdown()
                self?.focusInput()
            }
        }
        let fill = { [weak list] (words: String) in
            list?.clear()
            for f in known.filter({ words.isEmpty || $0.lowercased().contains(words) }).prefix(12) {
                let l = Kit.text(f).oneLine()
                l.cutStart()
                let b = Button().wear("flat", "menu-item")
                b.child = l
                b.whenClicked { add(f) }
                list?.add(b)
            }
        }
        fill("")
        e.onChange { [weak e] in fill(e?.trimmed.lowercased() ?? "") }
        e.onEnter { [weak e] in add(e?.text ?? "") }
        e.focus()
    }
    private func showCommands() {
        func to(_ mode: String) -> () -> Void { { app.send("setChat", ["mode": .string(mode)]) } }
        var all: [MenuLine] = [
            .item("bubble.left", tr("chat-ask"), to("Ask")), .item("list.bullet", tr("chat-technical-plan"), to("Plan")),
        ]
        if app.isStrict { all.append(.item("doc.text", tr("chat-requirement"), to("Business"))) }
        commands.popMenu(all + [
            .line, .item("pencil", tr("chat-new-conversation")) { [weak self] in self?.startNew() },
            .item("person.2", tr("menu-roles"), RolesPanel.show),
        ])
        focusInput()
    }
    private func showModel() {
        guard let c = state else { return }
        let k = Keyed()
        k.root.least.width = 320
        k.show(ChatContext.settings(c))
        // It is kept by what it fills, and gone with it.
        k.root.hold(k)
        settings = k
        Kit.popover(model, k.root).onClosed { [weak self] in self?.settings = nil }
    }

    // MARK: The conversation

    private func show(turnsOf c: ChatState) {
        let wanted = app.host.requirements?.items ?? []
        var rows = c.turns.map { t in
            let progress = t.proposal && t.current ? wanted.first { $0.id == t.requirement && !$0.tasks.isEmpty } : nil
            return Item("turn \(t.index)", version(t, progress, c.history)) { [weak self] in
                ChatTurnView.make(t, progress, inHistory: c.history, isNews: self?.isNews(t.index, progress) == true)
            }
        }
        if let l = c.live {
            rows.append(Item("live", version(l.startedAt)) { [weak self] in
                let live = ChatTurnView.Live(l)
                self?.live = live
                return live.root
            })
        } else {
            live = nil
        }
        let now = Shown(project: project, mode: c.mode, history: c.history, page: c.page)
        let isSame = shown == now
        shown = now
        // A reply that ends in view stays in view, now that it is drawn as a whole.
        let hasEnded = isSame && wasLive && c.live == nil && follows
        wasLive = c.live != nil
        if !isSame { jumps = true }
        turns.show(rows)
        changed()
        if hasEnded { after(60) { [scroll] in scroll.goToEnd() } }
        later { [weak self] in self?.settle() }

        empty.show(!rows.isEmpty ? [] : [Item("empty", version(c.mode)) {
            let (icon, title, more) = [
                "Ask": ("bubble.left", "chat-ask-about-project", "chat-answers-look-only-at"),
                "Plan": ("list.bullet", "chat-see-plan-first-then", "chat-pick-steps-add-them"),
            ][c.mode] ?? ("doc.text", "chat-start-from-business-goal", "chat-you-ll-see-goal")
            return Kit.empty(icon, tr(title), tr(more), compact: true)
        }])
        pager.show(c.pages < 2 ? [] : [Item("pager", version(c.page, c.pages)) {
            @MainActor func to(_ icon: String, _ words: String, _ page: Int, _ isOn: Bool) -> View {
                Kit.ghost(icon, tr(words)) { app.send("chatPage", ["page": .int(page)]) }.sensitive(isOn)
            }
            return row(
                4, to("chevron.left", "chat-earlier", c.page + 1, c.page < c.pages - 1),
                Kit.hint("\(c.pages - c.page) / \(c.pages)").oneLine(), to("chevron.right", "chat-later", c.page - 1, c.page > 0)
            ).align(.center)
        }])
    }
    /// Whether the tasks of a plan stand differently from when it was last drawn.
    private func isNews(_ index: Int, _ r: RequirementView?) -> Bool {
        guard let r else { return false }
        let now = version(r.status, r.tasks)
        let before = stood.updateValue(now, forKey: index)
        return before != nil && before != now
    }
    /// A conversation opens at the start of its latest reply; one being written is followed while its end is in view.
    private func settle() {
        guard scroll.isOnShow, scroll.position.page > 1 else { return }
        if jumps {
            guard let last = turns.root.kids.last, last.size.height > 0 else { return }
            jumps = false
            scroll.go(to: last.place(in: turns.root).minY)
        } else if follows, live != nil {
            scroll.goToEnd()
        }
    }
}
extension String {
    /// The words, when there are any.
    var filled: String? { isEmpty ? nil : self }
}
