// Stands in for the pages that are still being moved over from the Rust window.

import AppKit
import CoevonCore
@MainActor class P0 { let root: View = View(); func refresh(){}; func focus(){}; func opened(){}; func reveal(_ id:String){}; func toggle(_ n:Int)->Bool{false} }
@MainActor final class GuidePage: P0 { func clear(){}; func diagnoseWhenReady(){}; func finishTrial(){} }
@MainActor final class DrillP { var isInside = false; func up(){}; func leave(){}; var title = ""; var summary = ""; func changed(){}; func show(map:String?){} }
@MainActor final class GraphPage: P0 { let drill = DrillP(); func relayout(){}; func redraw(){}; func readActivity(){}; func open(at:String){}; func openMenuInMiddle(_ i:String){}; func press(_ k: Key, shift: Bool, adds: Bool)->Bool{false}; func fit(){}; func zoom(by: Double){}; var zoom: Double = 1; var legendHeight: Double = 1; func set(_ d: MapData, keep: Bool){} }
@MainActor final class FlowPage: P0 {}
@MainActor final class ModulesPage: P0 {}
@MainActor final class TodoPage: P0 { func copySelected(){} }
@MainActor final class ChangesPage: P0 { func show(_ s:String?){} }
@MainActor final class TasksPage: P0 { weak var now: View?; func pick(stage:String, of:String){} }
@MainActor final class TeamPage: P0 {}
@MainActor final class DetailsPane: P0 { func syncComposer(){}; func tell(_ k:String,_ s:[String],_ w:String){}; func open(tag:String){}; func focusFirst(){} }
@MainActor final class ChatPane: P0 { func saveDraft(){}; func selectionChanged(){}; func changed(){}; func focusInput(){} }
@MainActor enum SignalsPanel { static func show(boundary: Bool){} }
@MainActor enum ActivityPanel { static func refresh(){}; static func show(){} }
@MainActor enum TaskInfo { static func show(){} }
@MainActor enum RolesPanel { static func show(){} }
@MainActor enum AgentsPanel { static func show(){} }
@MainActor enum ModuleDialog { static func add(){} }
