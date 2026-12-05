# Coevon's interface in English. The same ids as zh-CN.ftl, which is the original; the window and the background
# service read the same file. Plain words that say what to do.

app-name = ArchMap

## Navigation
nav-explore = Explore
nav-work = Work with agents
nav-graph = Map
nav-flow = Flow
nav-modules = Interfaces
nav-todo = To-do
nav-changes = Changes
nav-tasks = Tasks

## Title bar
title-decisions = Waiting for you
title-decisions-count = { $count ->
    [0] Waiting for you: nothing
    [one] Waiting for you: 1 item
   *[other] Waiting for you: { $count } items
}
title-business = New requirement
title-open-project = Open project
title-switch-project = Switch project: { $name }

## More
menu-more = More
menu-open-project = Open project…
menu-open-map = Open map file…
menu-reload = Reload
menu-choose-repo = Choose code repository…
menu-reveal = Show in File Explorer
menu-roles = Roles and models
menu-agents = Workspace agents
menu-activity = Questions, map proposals and functions
menu-extensions = Extensions
menu-strict = Strict workflow: requirements, dispatch, item-by-item review
menu-appearance = Appearance
menu-theme-system = Use system setting
menu-theme-light = Light
menu-theme-dark = Dark
menu-motion = Motion
menu-motion-system = Use system animation setting
menu-motion-on = Animations on
menu-motion-reduced = Reduce animations
menu-language = Language
menu-language-system = Use system setting
menu-keys = Keyboard shortcuts

## Changes
changes-files = { $count ->
    [one] 1 file changed
   *[other] { $count } files changed
}

## Background service
host-strict-off = The strict workflow is off. Turn it on in More › Extensions, then try again.
host-language-unknown = That language isn't available, so the interface stays as it was.

## Tips
nav-graph-tip = Map (Ctrl+1)
nav-flow-tip = Flow (Ctrl+2)
nav-modules-tip = Interfaces (Ctrl+3)
nav-todo-tip = To-do (Ctrl+4)
nav-changes-tip = Changes not committed yet, whoever made them (Ctrl+5)
nav-tasks-tip = Tasks (Ctrl+6)
title-decisions-tip = Things waiting for you; pick one to go where it's handled (Ctrl+J)
title-business-tip = Say what you need in business terms and get a plan to review first (Ctrl+N)
title-open-project-tip = Open a project
title-project-tip = { $name }: switch to or open another project
title-pane = Side panel: details and chat
title-pane-tip = Side panel: details and chat (Ctrl+I)
title-search = Search steps, interfaces, files or functions
menu-open-project-tip = Pick the folder with the code: its map opens, or an agent draws one
menu-open-map-tip = When the map is kept apart from the code
menu-choose-repo-tip = When the map isn't in the code repository, pick the repository it belongs to
menu-strict-tip = Adds Tasks and New requirement; the map, to-do and changes stay as they are
menu-language-tip = The language of the interface; the words in a map are the project's own and stay as written

## Changes page
list-sep = ,{" "}
changes-title = Changes
changes-reading = Reading the code
changes-reading-said = Once it's read, the changes not yet committed in this repository are listed here by step. A large repository takes a few tens of seconds.
changes-unseen = Changes can't be seen right now
changes-none = No changes yet
changes-none-said = When you or any agent (Claude Code, Codex, Cursor…) changes code in this repository without committing, it shows up here within seconds, and the step on the map is marked as changed.
changes-sub = { $files ->
    [one] 1 file changed
   *[other] { $files } files changed
} · in { $steps ->
    [one] 1 step
   *[other] { $steps } steps
}
changes-sub-outside = {" "}· { $count ->
    [one] 1 file
   *[other] { $count } files
} off the map
changes-pulled-said = { $files ->
    [one] 1 file
   *[other] { $files } files
} · in { $steps ->
    [one] 1 step
   *[other] { $steps } steps
}
changes-pulled-outside = {" "}· { $count } off the map
changes-pulled = Just pulled
changes-seen = Got it
changes-seen-tip = Removes the marks from the map
changes-on-map = Show on map
changes-on-map-tip = Select this step on the map
changes-last-order = Last order: { $label }
changes-order-scope = It covers { $files ->
    [one] 1 file
   *[other] { $files } files
}. Copying the next order replaces it.
changes-out-of-scope = { $count ->
    [one] 1 file outside the order was changed
   *[other] { $count } files outside the order were changed
}
changes-out-of-scope-tip = An order only lets the agent change the files it lists; take a separate look at changes outside it.
changes-in-scope = All changes are within the order
changes-no-function = A change outside any function
changes-lines = { $file } · lines { $from }–{ $to }
changes-outside-order = Outside the order
changes-see-code = See code
changes-see-code-tip = Go into this function to see its code and what calls it
changes-open-file = Open file
changes-off-map = Changes off the map
changes-off-map-said = These files changed but belong to no step on the map.
changes-check-problems = { $count ->
    [one] The map check found 1 problem
   *[other] The map check found { $count } problems
}
changes-check-said = Usually a function was renamed or moved, so its place on the map can't be found. Hand this order to an agent; the map updates it hands back are listed above the map one by one, for you to choose.
changes-copy-follow = Copy the map-update order
changes-copy-follow-tip = Copy for an agent: bring the map up to date with the code

## To-do
todo-tab = To-do
todo-history-tab = Change log
todo-copy-selected = Copy selected
todo-copy-selected-tip = Copy the ticked items (Ctrl+Shift+C)
todo-clear = Clear
todo-clear-tip = Remove every item from the list
todo-strict-on = Turn on the strict workflow
todo-strict-on-tip = Also turned on or off under More › Extensions
todo-title = To-do
todo-strict-tasks = { $count ->
    [one] This project has 1 task record, from the strict workflow.
   *[other] This project has { $count } task records, from the strict workflow.
}
todo-selected = { $selected } of { $total } selected
todo-empty = The to-do list is empty
todo-empty-said = Select steps on the map and choose Add to to-do, or turn a plan from the chat into items here.
todo-go-graph = Pick steps on the map
todo-check-dispatch = Dispatch { $item }
todo-check-select = Select { $item }
todo-place = Find { $item } on the map
todo-place-tip = Find on the map
todo-not-on-map = This item isn't tied to a step on the map yet.
todo-approved-change = Approved map change
todo-plan-item = Plan item
todo-up = Move { $item } up
todo-down = Move { $item } down
todo-remove = Remove { $item } from the list
todo-role-tip = The role responsible here
todo-no-role = No role
todo-no-role-tip = Decide who is responsible before dispatching
todo-places = { $count ->
    [one] 1 place
   *[other] { $count } places
}
todo-writes-map = Updates the map
todo-keeps-map = Leaves the map
todo-fix-map = Fix the map
todo-draw-map = Draw the map
todo-map-only-tip = Changes only the map file. When done it comes back as a map update for you to review; it takes effect once reviewed
todo-steps = { $count ->
    [one] 1 step
   *[other] { $count } steps
}
todo-note-placeholder = What's wrong now, and what it should become
todo-note-name = Change note for { $item }
todo-approved-fixed = This was approved and can't be rewritten here. To change it, submit a new proposal.
todo-raw = Show raw data
todo-files = Files it may change ({ $count } added)
todo-files-placeholder = More files, relative to the repository, one per line
todo-files-name = Files { $item } may change
todo-give = Copy for an agent
todo-give-tip = Copy the ticked items as one order with its scope (Ctrl+Shift+C)
todo-hand-over = Hand to an agent
todo-hand-over-said = The ticked items become one order with its scope: change only the files it lists. Paste it to your agent: Claude Code, Codex and Cursor all work.
todo-pick-one = Tick at least one item first.
todo-changes-show = While the agent works, the steps it changes show on the Changes page.
todo-dispatch = This dispatch
todo-dispatch-empty = Tick the items to dispatch; each role's share shows here.
todo-review = Review and dispatch
todo-preparing = Checking the task scope…
todo-review-next = Next you'll see each role's files and what will be sent. Worktrees are made only after you confirm.
todo-give-own-tip = Don't dispatch: copy one order with its scope for your own agent (Ctrl+Shift+C)
todo-pick-first = Tick what to copy in the to-do list first.
todo-order-label = To-do, { $count ->
    [one] 1 item
   *[other] { $count } items
}
todo-copied = { $count ->
    [one] Copied 1 item.
   *[other] Copied { $count } items.
}
todo-copied-paste = { $count ->
    [one] Copied 1 item; paste it to your agent.
   *[other] Copied { $count } items; paste them to your agent.
}
todo-remove-ask = Remove { $item }?
todo-remove-said = Its note and scope go too. This can't be undone.
todo-remove-do = Remove
todo-clear-ask = Clear the to-do list?
todo-clear-said = { $count ->
    [one] The 1 item will be removed. This can't be undone.
   *[other] All { $count } items will be removed. This can't be undone.
}
todo-history-empty = No change log yet
todo-history-empty-said = Merged tasks and changes recorded by hand are listed here by time.
todo-more = More
todo-qa = Q: { $question }
    A: { $answer }
todo-no-note = No note
todo-locate = Find { $id }

## Page header
header-stages-steps = { $stages ->
    [one] 1 stage
   *[other] { $stages } stages
} · { $steps ->
    [one] 1 step
   *[other] { $steps } steps
}
header-modules = { $modules ->
    [one] 1 interface
   *[other] { $modules } interfaces
} · { $links ->
    [one] 1 connection
   *[other] { $links } connections
}
header-graph-tip = The main path runs left to right; each interface sits under the stage that uses it most
header-flow-tip = In the order things run
header-all-edges = All connections
header-all-edges-tip = Draw every connection between steps and interfaces
header-requirements = Requirement status
header-requirements-tip = Mark each step with the status of its requirement: in progress, waiting for you, failed, done
header-add-module = Add interface
header-add-module-name = Add an interface module

## Assembly tray
tray-empty = No steps yet: choose Add to new project… on a step of another repository
tray-count = { $steps ->
    [one] 1 step
   *[other] { $steps } steps
} · { $landed } landed
tray-project = New project “{ $name }”
tray-open = Open
tray-open-tip = Open the new project's map
tray-next = Next not landed: { $id }
tray-next-tip = The step whose code isn't in the new project yet
tray-undo = Undo
tray-undo-tip = Undo the last assembly change (Ctrl+Z)
tray-redo = Redo
tray-redo-tip = Redo (Ctrl+Y)
tray-copy = Copy assembly order
tray-copy-tip = Lists only the files and functions each module takes along, for your agent
tray-name = Assembly tray
tray-undone = Undone: { $what }
tray-redone = Redone: { $what }

## Find in the repo group
library-empty-group = The repo group is empty. Add repositories under Repo group in the project menu first.
library-placeholder = Names, descriptions or function names, in any language
library-title = Find in the repo group
library-compare = Compare
library-compare-tip = Pick two to four steps to compare size, interfaces, tests, callers and the last change
library-close = Close
library-picked = { $count ->
    [one] 1 step picked
   *[other] { $count } steps picked
}
library-picked-max = ; four at most
library-picked-more = ; pick one more to compare
library-none = Nothing found. Try other words, or a function name.
library-found = { $count ->
    [one] 1 found
   *[other] { $count } found
}
library-kind-stage = Stage
library-kind-step = Step
library-kind-module = Interface
library-tick = Compare { $repo } { $id } { $title }
library-row-name = { $title }, { $where }
compare-size = Size
compare-size-said = { $files ->
    [one] 1 file
   *[other] { $files } files
} · { $functions ->
    [one] 1 function
   *[other] { $functions } functions
} · { $lines } lines
compare-interfaces = Interfaces
compare-takes-from = Takes from
compare-tests = Tests
compare-tests-said = { $count ->
    [one] 1 test file names it
   *[other] { $count } test files name it
}
compare-no-tests = No tests found
compare-callers = Called from
compare-callers-said = about { $count } places
compare-changed = Last change
compare-license = License
compare-no-license = No license file found
compare-share-alike = {" "}(asks derived work to be shared alike)
compare-unknown-license = Has a license file, but which one isn't recognised
compare-open = Open
compare-open-tip = Open this repository's map with this step selected
compare-open-name = Open { $repo } { $id }
compare-title = Side by side
compare-approximate = Tests and callers are found by function name, so the counts are approximate; lines count the files the step's code is in.

## Repo group
group-drop = Add to the repo group
group-cloning = Cloning…
group-checking = Checking for updates…
group-pulling = Pulling…
group-not-here = Not on this computer
group-dirty = Has uncommitted changes
group-diverged = Both sides have new commits
group-behind = { $count ->
    [one] 1 commit behind
   *[other] { $count } commits behind
}
group-pulled = New commits just pulled
group-no-map = No map yet
group-latest = Up to date
group-system = System map: the group's repositories together
group-system-tip = Each repository is a group; connections between them are inferred from the code (network interfaces, messages); those marked “maybe” are uncertain
group-current = Current: { $name }
group-find = Find in the repo group…
group-find-tip = Module library: every repository's stages, steps and interfaces, by name, description or function name
group-manage = Manage the repo group…
group-start = Repo group: several repositories together…
group-missing-here = This repository isn't on this computer. Clone it from its Git address in the repo group.
group-added = Added to the repo group: { $names }.
group-no-git = { $names }: no Git repository there.
group-already = These repositories are already in the group.
group-add-folder = Add folder…
group-add-folder-tip = A repository, or a folder holding several; you can also drag folders into the window
group-clone = Clone from a Git address…
group-clone-tip = Cloned with your own Git; Coevon keeps no accounts or tokens
group-check = Check for updates
group-check-tip = Ask each repository's remote for new commits; your code isn't changed
group-pull-all = Pull all
group-pull-all-tip = Fast-forward only; repositories with uncommitted changes or new commits on both sides are left alone, and the reason is given
group-hourly = Check every hour
group-hourly-tip = Ask each remote for new commits in the background; your code isn't changed; anything new shows next to the repository
group-save = Save as file…
group-save-tip = Only names and Git addresses, no paths on this computer; put it in your team's repository and others open the same group
group-load = Open a repo group file…
group-load-tip = A group someone saved; repositories missing here are listed, to clone in one click
group-title = Repo group
group-close = Close
group-said = Several repositories together: each with its own map, switched from the project menu (Ctrl+Shift+1 to 9). Taking one out of the group doesn't delete its folder.
group-empty = The repo group is empty. Add a folder, or clone from a Git address.
group-row = { $name } ({ $short })
group-row-current = { $name } ({ $short }) · current
group-open = Open
group-open-tip = Open this repository's map
group-pull = Pull
group-pull-tip = Fast-forward only
group-fetch = Clone
group-fetch-tip = Clone from its Git address into a folder you choose
group-fetch-name = Clone { $name }
group-remove = Remove
group-remove-ask = Take { $name } out of the repo group?
group-remove-said = It's only taken out of the group; the folder and its code stay as they are.
group-remove-tip = Take it out of the group; the folder stays
group-open-name = Open { $name }
group-pull-name = Pull { $name }
group-remove-name = Remove { $name }
group-map-only = Map only
group-map-only-name = { $name } map only
group-map-only-tip = For very large repositories: show the map without reading the code, saving memory; the changes page, going below the map and connections on the system map are off for it
group-url-placeholder = https://… or git@…
group-url = Git address
group-branch-placeholder = Branch (optional)
group-branch = Branch
group-clone-title = Clone from a Git address
group-clone-where = Choose where…
group-cancel = Cancel
group-clone-said = Cloned with your own Git. Coevon keeps no accounts or tokens; Git asks you to sign in when it needs to.
group-cloning-said = Cloning { $name }; it appears in the repo group when done.
group-file-name = repo-group
group-saved = Saved. Put it in your team's repository and others open the same group.
group-still-missing = Not on this computer yet: { $names }. Choose Clone in the list.
group-all-here = Every repository in the group is on this computer.
group-drawing = Drawing the system map: reading each repository's map and code to find their connections…
group-not-drawn = The system map wasn't drawn.
group-drawn = System map: { $repos ->
    [one] 1 repository
   *[other] { $repos } repositories
}, { $links ->
    [one] 1 connection
   *[other] { $links } connections
}
group-drawn-maybe = , { $count } of them only maybe
group-drawn-lost = ; { $count } could not be placed on a step
group-drawn-unread = ; { $names } map only, so its connections weren't inferred
group-drawn-end = .

## Putting a new project together
how-as-is = Use as is
how-rework = Rework
how-reference = Reference only
assembly-need-group = Add this repository to the repo group first (project menu › Repo group); then its steps can go into a new project.
assembly-to-last = Add to the last new project: { $name }
assembly-to-new = Make a new project…
assembly-name-placeholder = Name of the new project (optional; the folder name otherwise)
assembly-name = Name of the new project
assembly-add-title = Add { $steps } to a new project
assembly-add-do = Add
assembly-cancel = Cancel
assembly-add-said = The new project's map is the assembly plan: each step notes the repository and commit it came from; then say how it's used and what to add or take out.
assembly-same-file = { $id } and { $with } both bring { $file }: before the order, choose to rename, merge or keep one
assembly-step-warning = { $id }: { $said }
assembly-added-warn = Added to { $project }: { $steps }. Note: { $warnings }.
assembly-added = Added to { $project }: { $steps }. Open it to say how each is used and copy the assembly order.
assembly-warning-sep = ;{" "}
assembly-how = How it's used
assembly-add = To add
assembly-remove = To take out
assembly-reading = Reading the source repository's code to find the functions it takes along…
assembly-plan-title = How { $id } { $title } is used
assembly-save = Save
assembly-from = From { $source }'s { $step }, commit { $commit }.
assembly-functions = Functions it takes along
assembly-cannot = Can't be worked out right now; the assembly order lists them as usual.
assembly-took = { $files ->
    [one] 1 file
   *[other] { $files } files
}, about { $lines } lines
assembly-took-needs = ; it also calls functions of { $steps } in the source
assembly-took-end = . Untick what to leave behind.
assembly-function = { $file }  { $name } (lines { $from }–{ $to })
assembly-keep = Take { $name }
assembly-writing = Writing the assembly order: reading each source repository's code to find what each module takes along…
assembly-source-files = { $name }: { $files }
assembly-source-more = { $name }: { $files } and more ({ $count } files)
assembly-source-changed = A source repository changed: { $said }. Source repositories shouldn't change while a project is put together; check who changed it.
assembly-copied = Copied the assembly order; paste it to your agent. It should read only the files the order lists.
assembly-order-label = Assembly order
assembly-not-written = The assembly order wasn't written.
assembly-copy = Copy assembly order
assembly-copy-tip = Lists only the files and functions each module takes along, for your agent
