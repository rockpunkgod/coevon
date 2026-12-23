// The pages, made once and kept. Each reads what it shows from the app when it is told to look again.

@MainActor final class Pages {
    let guide = GuidePage()
    let graph = GraphPage()
    let flow = FlowPage()
    let modules = ModulesPage()
    let todo = TodoPage()
    let changes = ChangesPage()
    let tasks = TasksPage()
    let team = TeamPage()
    let details = DetailsPane()
    let chat = ChatPane()

    func root(_ view: String) -> View {
        switch view {
        case "guide": return guide.root
        case "graph": return graph.root
        case "flow": return flow.root
        case "modules": return modules.root
        case "todo": return todo.root
        case "changes": return changes.root
        case "tasks": return tasks.root
        default: return team.root
        }
    }
    func refresh(_ view: String) {
        switch view {
        case "guide": guide.refresh()
        case "graph": graph.refresh()
        case "flow": flow.refresh()
        case "modules": modules.refresh()
        case "todo": todo.refresh()
        case "changes": changes.refresh()
        case "tasks": tasks.refresh()
        default: team.refresh()
        }
    }
    func focus(_ view: String) {
        switch view {
        case "graph": graph.focus()
        case "flow": flow.focus()
        case "modules": modules.focus()
        default: root(view).focusFirst()
        }
    }
}
