// Stands in for the pages that are still being moved over from the Rust window.

import AppKit
import CoevonCore
@MainActor class P0 { let root: View = View(); func refresh(){}; func focus(){}; func opened(){}; func reveal(_ id:String){}; func toggle(_ n:Int)->Bool{false} }
@MainActor final class GuidePage: P0 { func clear(){}; func diagnoseWhenReady(){}; func finishTrial(){} }
@MainActor final class ChatPane: P0 { func saveDraft(){}; func selectionChanged(){}; func changed(){}; func focusInput(){} }
