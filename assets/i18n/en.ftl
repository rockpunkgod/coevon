# Coevon's interface in English. The same ids as zh-CN.ftl, which is the original; the window and the background
# service read the same file. Plain words that say what to do.

app-name = Coevon

## Feature map
nav-guide = Feature map
nav-guide-tip = Explore the project and choose what AI may edit
guide-intro = Unlock the features to change. Open Details to follow the code.
guide-count = { $count } features
guide-search = Find a feature, page or file
guide-plan = Your changes
guide-locked = All features are locked. Choose one to start.
guide-green = Editable
guide-red = Locked
guide-diagnose = Project check
guide-diag-search = Search requests, fields or files
guide-diag-issues = Mismatches · { $errors }   Needs review · { $review }
guide-diag-count = Matched { $messages } desktop and { $web } web requests
guide-diag-note = Expand for source locations. Checks cover names, fields, some types, paths and translations. Test runtime behaviour separately.
guide-diag-limited = Some checks or results were limited.
guide-diag-changed = The feature list changed. Select the features you want to allow again.
guide-diag-none = No supported requests were found. This does not verify the project.
guide-diag-empty = No checks match your search.
guide-diag-refresh = Check again
guide-diag-source = Request or reference
guide-diag-receiver = Request definition
guide-diag-schema = Expected fields
guide-diag-handler = Handler
guide-diag-candidate = Possible match
guide-diag-missing = Missing fields · { $keys }
guide-diag-extra = Extra fields · { $keys }
guide-diag-matched = Request matched
guide-diag-unknownmethod = The receiver has no such request. Check the spelling.
guide-diag-missingfields = The receiver requires more fields.
guide-diag-rejectedfields = The receiver rejects these extra fields.
guide-diag-extrafields = The receiver may ignore these undeclared fields.
guide-diag-conditionalfields = Only some branches send the expected fields.
guide-diag-unverified = The request name or fields could not be verified from source.
guide-diag-ambiguousserver = Several receivers could match.
guide-diag-ambiguoussender = Several senders could match.
guide-diag-noserver = No matching receiver was found.
guide-diag-nosender = Receiver found, but the desktop sender could not be identified.
guide-diag-requestenvelope = The request appears to be missing a top-level field. Check the method and parameters.
guide-diag-replyid = The window waits for a reply by ID. Check that it sends this request’s id.
guide-diag-reply = Where the window reads the reply ID
guide-trace-open = Locate error
guide-trace-paste = Paste the lines with file names and line numbers
guide-trace-local = Checked locally. Remove private information first.
guide-trace-find = Find locations
guide-trace-back = Back to checks
guide-trace-note = In trace order. Check the code version as line numbers may have moved.
guide-trace-empty = No project locations found. Check the paths and include file names and line numbers.
guide-trace-range = No such line in this file. Check the version.
guide-trace-unavailable = File unreadable or too large.
guide-trace-steps = Steps referencing this file
guide-trace-limited = Showing the first 64 locations.
guide-trace-long = Over 256 KiB. Paste only the stack trace.
guide-diag-unmatchedrequest = No endpoint matches both the method and the path.
guide-diag-ambiguousrequest = Several endpoints match. Check which one is used.
guide-diag-unresolvedimport = The local component or function could not be resolved.
guide-diag-skippedfile = This file could not be read or parsed.
guide-diag-dynamicrequest = The request method or path depends on runtime values.
guide-diag-methodmismatch = This path was found only for { $methods }.
guide-diag-unobserved = No desktop call found · { $count }
guide-diag-nodesktopcall = Not seen in scanned desktop code. Tests or other clients may use it.
guide-diag-draft = First map gaps · { $count }
guide-diag-withoutfunctions = No function was recognized when drafting the map.
guide-diag-unreached = No path from a draft step reached this file.
guide-diag-notindexed = The file could not be read when drafting the map.
guide-diag-translationcount = Read { $count } messages in { $files } language files
guide-diag-invalidtranslation = This translation could not be parsed. Check braces, indentation and plurals.
guide-diag-duplicatetranslation = This message is defined twice in one file.
guide-diag-missingtranslation = Another language has this message. Check whether it needs translating here.
guide-diag-translationvariables = The placeholders differ between languages.
guide-diag-varmissing = Missing placeholders · { $keys }
guide-diag-varextra = Extra placeholders · { $keys }
guide-diag-translation = Language file
guide-diag-reference = Comparison
guide-diag-typemismatch = The value type does not match the receiver.
guide-diag-types = { $field } expects { $expected } and received { $actual }.
guide-type-text = text
guide-type-number = a number
guide-type-boolean = a boolean
guide-type-list = a list
guide-type-object = an object
guide-type-null = null
guide-pending = Selected, locked
guide-unpick = Deselect this feature
guide-picked = Selected { $names }
guide-lock = Lock this feature
guide-unlock = Allow AI to change this feature in the trial copy
guide-readonly = View only
guide-allowed = Can edit { $names }
guide-affects = May affect { $names }
guide-handles = Handles requests from { $names }
guide-shows = Displays { $names }
guide-requests = Sends requests to { $names }
guide-page-name = { $name } page
guide-api-name = { $name } API
guide-check = Also check { $names } afterwards
guide-affected-all = Explore impact · { $count } features
guide-impact-limited = This impact list is incomplete. Check the code and tests.
guide-filter-all = All
guide-filter-pages = Pages
guide-filter-api = APIs
guide-filter-selected = Selected
guide-filter-impact = Selection & impact
guide-allowed-count = { $count } selected. Use Selected to review each one.

guide-goal = What should change?
guide-original = Original goal
guide-placeholder = For example, send just one receipt after payment
guide-trial = Try it
guide-undo = Undo
guide-undo-tip = Check for conflicts first. Undo a merged change only after you confirm.
guide-undo-pick = Which change should be undone?
guide-undo-preview = Check before undoing
guide-nothing = No merged change to undo
guide-preview-note = Try changes in a copy. Your project updates when you confirm a merge.
guide-details = Details
guide-raw = Export full Git diff
guide-raw-saved = Git diff saved in the task folder
guide-evidence = Show evidence
guide-inspect-map = Code map
guide-rebuild-map = Rebuild map
guide-rebuild-map-tip = Build and open a new draft from the current code, keeping the original map.
guide-clear = Lock all
guide-reading = Finding features and pages…
guide-empty = No matching features. Try the code map.
guide-more = Show more ({ $count } left)
guide-file-count = Files AI may edit · { $count }
guide-locked-files = Shared files still locked
guide-stays-locked = Files shared with { $names } stay locked.
guide-shared-only = A selected feature has no unlocked files. Check shared files or deselect it.
guide-shared-file = { $file } is locked by another feature. Check your selection.
guide-no-links = No other links found. Check behaviour in the app.
guide-incomplete = Skipped files · { $skipped }. Unmatched references · { $unmatched }. Some effects may be missing.
guide-limited = Only some relationships are shown. Review the code map.
guide-not-mapped = Found in source with no matching step on the map. You can inspect the code but cannot grant edit access here.
guide-pin = Add to map
guide-pin-info = Only the map below will change. The source stays untouched. Saving locks all features and keeps your goal.
guide-pin-inside = The map is inside your project. It will have an uncommitted change.
guide-pin-added = Added to the map. Select Locked when you want to try a change.
guide-stale = The map changed. Reopen the project.
guide-unavailable = Features are unavailable. You can still open the code map.
guide-retry = Reload
guide-enable = Enable trials
guide-enable-note = Coevon will use a separate copy and check the scope and review results before merging.
guide-confirm = Review this trial
guide-confirm-copy = Create trial copy
guide-copy = Your project stays unchanged
guide-confirm-note = After creating the copy, start AI in Tasks. Changes beyond the agreed files cannot pass acceptance.
guide-role-details = Models, review and files
guide-review-pending = Finish the pending review first.
guide-note-required = Describe the change in 1–2,000 characters.

guide-explain = Explain with AI
guide-explain-tip = Review the context and choose a model in chat. Sending may incur a charge.
guide-explain-which = Which feature would you like explained? It can stay locked.
guide-draft = Preview question
guide-keep-draft = Chat preserved. Finish the reply or draft first.
guide-prompt = Explain { $names } in plain language. Give each feature a short name, what users do, which pages or actions could be affected, and one manual check. Cite the supplied evidence, flag uncertainty and leave files untouched.

guide-report = Change report
guide-clean = Checked. All changes stayed within scope.
guide-unknown = The change scope has not been verified yet.
guide-scope-error = Scope check failed. Open Details for the reason.
guide-stop = Merge blocked
guide-resolve = Restore the locked files first
guide-preflight-failed = Trial copy not created
guide-preflight-help = A local tool or permission check failed. Open Details, then check the tools and review settings below.
guide-switch-help = The current tool cannot isolate edits here. Switching to Codex rechecks permissions without starting a model or changing defaults.
guide-switch = Use Codex for { $role } this time
guide-preflight-ok = Local checks passed. Creating the copy does not start AI.
guide-outside = The trial changed { $names } without permission. Review the details.
guide-changed = { $names } · files changed { $count }
guide-file-change = Files changed · { $count }
guide-said = Reported by the implementer · { $note }
guide-no-tests = No tests were specified. Check manually.
guide-failed = Tests failed · { $names }
guide-test-count = Checks with verified passes · { $passed } / { $total }
guide-manual = Try “{ $names }” in a test environment. Compare the result with your goal, then repeat a previously working action.
guide-page-check = Open { $page } in a test environment, try “{ $names }”, then reload and check the result.

guide-connect = Connect AI tools
guide-editor-pick = Choose a local tool
guide-global = Updates your user settings. Every window of this tool can query this project through Coevon in read-only mode. An existing file will be backed up.
guide-local = Configure Claude Code for you in this project only. Coevon queries are read-only.
guide-editor-none = No Cursor, Windsurf or Claude Code found. Install and open one, then try again.
guide-editor-save = Set up read-only access
guide-editor-saved = Settings saved. Reload the tool and confirm Coevon is enabled.
guide-editor-same = Already configured for this project. No changes made.
guide-backup = Previous settings saved in { $file }
guide-editor-missing = Tool not found. Check its installation.
guide-editor-home = Cannot locate the home folder.
guide-editor-invalid = Settings left intact. Check the file path and JSON format.
guide-editor-conflict = Another Coevon connection exists or the settings just changed. Nothing was overwritten.
guide-editor-rollback-incomplete = Some changes could not be undone. Check these files before trying again.
guide-editor-claude = Coevon does not launch Claude Code for setup. Use mcp-config to view the read-only configuration for this project and add it through your trusted setup.
guide-agent-intro = Give AI a short project guide to find where to start, check impact and read just the relevant lines. Existing instructions stay in place.
guide-agent-fallback = No tools detected. You can still add a shared AGENTS.md.
guide-agent-protect = Limit direct edits to this selection
guide-agent-select = Select editable features on the map first. Shared files require all their features.
guide-agent-limit = { $tools } will use this selection for direct edits. Files allowed · { $count }. Enable hooks in the tool. Shell commands and other writes are outside this check.
guide-agent-saved-scope = Saved for { $tools } · Files allowed { $count }. Leave the box clear to keep the current selection.
guide-agent-current = Previously saved files
guide-agent-local-paths = Edit limits use these project settings. Review local paths before committing them.
guide-agent-mcp = Also connect two read-only MCP tools
guide-agent-project-mcp = Adds read-only MCP settings to the project. Check local paths before committing them.
guide-agent-apply = Set up project
guide-agent-off = Remove limits
guide-agent-off-note = Remove Coevon’s direct edit limits and keep the project guide and read-only connections.
guide-agent-remove = Remove guide
guide-agent-remove-note = Remove Coevon’s instructions and local paths. Keep the map, your own instructions and existing MCP connections.
guide-agent-removed = Settings updated. Reload your AI tool.
guide-agent-ready = Local query passed. Reopen the AI tool and review its project settings.
guide-agent-probe = Local connection check failed. Check Coevon and the map.
guide-agent-stale = Map or saved scope changed. Review editable features again.
guide-agent-no-hook = Direct edit limits are available for Codex and Claude Code.

guide-topic-refund = Refunds
guide-topic-checkout = Checkout
guide-topic-login = Sign-in
guide-topic-payment = Payments
guide-topic-email = Email
guide-topic-order = Orders
guide-topic-cart = Cart
guide-topic-search = Search
guide-topic-profile = Profile
guide-topic-settings = Settings
guide-topic-database = Database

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
menu-activity = Questions, map proposals and functions to place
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
menu-map-language = Map language
menu-map-language-auto = Follow interface language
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
menu-open-project-tip = Pick the folder with the code: its map opens, or one is drafted from the code, without a model
menu-open-map-tip = When the map is stored outside the code folder
menu-choose-repo-tip = When the map isn't in the code repository, pick the repository it belongs to
menu-strict-tip = Adds Tasks and New requirement; the map, to-do and changes stay as they are
menu-language-tip = The language of the interface; the words in a map are the project's own and stay as written

## Changes page
list-sep = ,{" "}
changes-title = Changes
changes-reading = Reading the code
changes-reading-said = Once it's read, the changes not yet committed in this repository are listed here by step. A large repository takes a few tens of seconds.
changes-unseen = Changes can't be seen right now
drill-changes-incomplete = Some changes may be missing. Coevon will retry automatically.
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
todo-empty-said = Select steps on the map and choose “Add to to-do”, or turn a plan from the chat into items here.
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
todo-keeps-map = Doesn't change the map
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
group-start = Repo group: view several repositories together…
group-missing-here = This repository isn't on this computer. Clone it from its Git address in the repo group.
group-added = Added to the repo group: { $names }.
group-no-git = { $names }: no Git repository there.
group-already = These repositories are already in the group.
group-add-folder = Add folder…
group-add-folder-tip = A repository, or a folder holding several; you can also drag folders into the window
group-clone = Clone from a Git address…
group-clone-tip = Cloned with your own Git; the application doesn't store accounts or tokens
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
group-clone-said = Cloned with your own Git. The application doesn't store accounts or tokens; Git asks you to sign in when it needs to.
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

## Details pane
details-what-s-wrong-now = What's wrong now and what it should become (can stay empty; fill it in after copying)
details-notes = Notes
details-how-change = How to change it
details-copy-change-order = Copy change order
details-copy-change-order-paste = Copy the change order to paste to an agent (Ctrl+C)
details-add-do = Add to to-do
details-add-do-list-hand = Add to the to-do list, to hand to an agent together later (Ctrl+Enter)
details-preview-change-order = Preview the change order
details-goals-pick-any = Goals (pick any)
details-write-change-order = Write a change order
details-properties = Properties
details-click-step-or-interface = Click a step or interface to see its code and what changing it would reach.
details-how-do-i-select = How do I select several?
details-shift-click-select-run = Shift-click to select a run; Ctrl-click to add one at a time.
details-text = : { $note }
details-interface-module = Interface module · { $group } · { $kind }
details-from = {" "}· from { $source }
details-enter-step = Enter this step
details-enter-interface = Enter this interface
details-see-functions-in-step = See the functions in this step and how they call each other (or double-click it, or press Enter)
details-see-functions-use-or = See the functions that use it (or double-click it, or press Enter)
details-stage-reviewed = Stage { $id } reviewed
details-you-ve-looked-at = You've looked at how this stage is split and its steps; it's no longer marked as a draft
details-draft-worked-out-from = { $id } { $name } is a draft worked out from the code; nobody has reviewed it yet.
details-functions = Functions
details-lines = { $file } · lines { $line }–{ $end }
details-line = { $file } · line { $line }
details-back-map-with-selected = Back to the map, with { $id } selected
details-belongs = Belongs to
details-function-isn-t-in = This function isn't in any step of the map.
details-agent-changing-function = An agent is changing this function.
details-function-has-changes-not = This function has changes not yet committed.
details-ask = Ask
details-ask-about-function-step = Ask about this function and the step it's in
details-copy-change-order-for = Copy a change order for this function, to paste to your agent
details-add-do-list-under = Add to the to-do list, under the step it belongs to
details-open-in-vs-code = Open in VS Code
details-code = Code of { $str }
details-code-2 = Code
details-only-first-200-lines = Only the first 200 lines; see the rest in VS Code.
details-none = None
details-no = No { $label }
details-previous-step = Previous step
details-next-step = Next step
details-waiting-for-you = Waiting for you
details-text-2 = { $asks }
details-count = { $count ->
    [one] 1 place to check
   *[other] { $count } places to check
}
details-no-code-marked = No code marked
details-text-3 = { $count }
details-found-automatically = Found automatically: { $at }
details-written-in-map = Written in the map
details-conditions = Conditions
details-facts = { $facts ->
    [one] 1 item
   *[other] { $facts } items
}
details-agent-work = Agent work
details-working = { $working ->
    [one] 1 task
   *[other] { $working } tasks
}
details-none-2 = None
details-acceptance-criteria = Acceptance criteria
details-not-written-yet = Not written yet
details-total = { $total ->
    [one] Written
   *[other] All { $total } written
}
details-written = { $written } of { $total } written
details-history = History
details-count-2 = { $count ->
    [one] 1 entry
   *[other] { $count } entries
}
details-used-by = Used by
details-no-steps = No steps
details-settings = Settings
details-run-evidence = Run evidence
details-evidence = { $evidence ->
    [one] 1 record
   *[other] { $evidence } records
}
details-taking-brings = Taking it brings
details-files = { $files ->
    [one] 1 file
   *[other] { $files } files
} · about { $lines ->
    [one] 1 line
   *[other] { $lines } lines
}
details-open-see = Open to see
details-reach = Reach
details-reaches-nothing-else = Reaches nothing else
details-reach-2 = { $reach ->
    [one] 1 place
   *[other] { $reach } places
}
details-no-code-location-recorded = No code location recorded yet.
details-working-out = Working it out…
details-can-be-worked-out = It can be worked out once the code has been read; open it again in a moment.
details-files-2 = { $files ->
    [one] 1 file
   *[other] { $files } files
}, about { $lines ->
    [one] 1 line
   *[other] { $lines } lines
}, { $t ->
    [one] 1 function
   *[other] { $t } functions
}
details-uses-outside = ; uses { $outside ->
    [one] 1 library function
   *[other] { $outside } library functions
}
details-also-needs-these-steps = ; also needs these steps:{" "}
details-depends-on-no-other = ; depends on no other step.
details-can-t-be-worked = It can't be worked out right now.
details-timing = Timing
details-state = State
details-settings-2 = Settings
details-records = Records
details-pins = Pins
details-interrupts = Interrupts
details-priority = { $get }  priority { $get2 }
details-no-step-uses-yet = No step uses it yet.
details-via = Via
details-attached = Attached
details-requirements = Requirements ({ $count })
details-version = Version { $version }
details-item-by-item-review = Item-by-item review { $passed }/{ $total }
details-n-r = 
    { $r ->
    [one] 1 more
   *[other] { $r } more
}
details-acceptance-conditions = Acceptance conditions
details-not-dispatched-yet = Not dispatched yet.
details-version-2 = Version { $version } · { $titled }
details-task-dispatched-from-version = Task dispatched from version { $version }
details-view-task = View task
details-view-task-2 = View task: { $name }, { $state }
details-open-questions = Open questions ({ $count })
details-answer-sent = Answer sent
details-related-map-proposals-waiting = Related map proposals waiting for approval ({ $count })
details-proposal-handled = Proposal handled
details-code-changed-so-old = The code changed, so the old result has expired and doesn't count as passing; run the tests again and import them to get red or green back.
details-some-bound-tests-failed = Some bound tests failed or errored, so this doesn't pass.
details-all-bound-tests-pass = All bound tests pass on the current code.
details-state-no-results-imported = State: no results imported yet for the bound tests.
details-review = Review { $result }: { $checkLabel } · { $reason }
details-claimed-agent-says = Claimed (agent says):{" "}
details-latest-progress-agent-says = Latest progress (agent says):{" "}
details-code-changed-so-old-2 = The code changed, so the old result doesn't count as passing; run the tests again and import them to get red or green back.
details-no-results-imported-yet = No results imported yet for the bound tests.
details-latest-review = Latest review
details-no-agent-says-s = No agent says it's working on this step.
details-past-decisions = Past decisions ({ $count })
details-q = Q:{" "}
details-options = Options:{" "}
details-text-4 = A:{" "}
details-your-note = Your note
details-question = Question
details-asked = { $provider } asked
details-asked-in-task = Asked in task "{ $named }"
details-asked-in-task-2 = Asked in a task
details-also-on = Also on { $join }
details-how-are-these-criteria = How are these criteria used?
details-they-re-written-on = They're written on this step and saved with the map. At review each one is judged as passed, failed or can't tell; a step without criteria is reviewed against the general delivery standard.
details-save-acceptance-criteria = Save acceptance criteria
details-there-are-changes-not = There are changes not yet written to the map.
details-map-changed-or-step = The map changed, or this step is no longer on it, so nothing was saved. What you filled in is still here.
details-writing-map = Writing to the map…
details-written-map-stays-after = Written to the map; it stays after reopening.
details-not-saved-what-you = Not saved; what you filled in is still here:{" "}
details-reload-press-save =
    {""}
    Reload the map (F5) and press Save again.
details-no-tests-bound-yet = No tests bound yet. Bind test cases from a JUnit report and imported results show on each step as red, green or out of date.
details-count-3 = { $count ->
    [one] 1 test case bound
   *[other] { $count } test cases bound
}: red if any fails, green if all pass; after the code changes, old results are marked out of date and don't count as passing.
details-bound-tests-one-per = Bound tests (one per line, as classname::name from JUnit)
details-save-bindings = Save bindings
details-import-test-results = Import test results
details-junit-xml-file-in = A JUnit XML file in the workspace, such as build/test-results.xml
details-import = Import
details-written-map = Written to the map.
details-importing = Importing…
details-imported-refreshing-red-green = Imported; refreshing red and green on the map.
details-not-imported = Not imported:{" "}
details-saved-with-time-was = Saved with the time it was attached, shown as it was.
details-open-code = Open code { $a }
details-open = Open { $fullPath }
details-copy-code-location = Copy code location { $a }
details-code-location-copied = Code location copied
details-copy-code-location-2 = Copy code location
details-anchors = { $anchors ->
    [one] 1 more
   *[other] { $anchors } more
}
details-count-4 = { $count ->
    [one] 1 item
   *[other] { $count } items
} · { $join }
details-one-continuous-run = {" "}· one continuous run
details-code-count = Code ({ $count ->
    [one] 1 file
   *[other] { $count } files
})
details-trace-along-data-control = Trace along data and control flow
details-text-5 = { $text } { $n }
details-trace-n = Trace { $text }, { $n ->
    [one] 1 place
   *[other] { $n } places
}
details-what-changing-would-reach = What changing this would reach (D)
details-what-depends-on-u = What this depends on (U)
details-downstream = Downstream
details-upstream = Upstream
details-level = Level { $key }: { $join }{ $ids }
details-in-all = , { $count } in all

## Map data
mapdata-model = , model { $modelText }.
mapdata-claude-code-sends-list = Claude Code sends the list and the project content it needs to Anthropic, through Proxy Guard
mapdata-claude-code-sends-list-unix = Claude Code sends the list and the project content it needs to Anthropic
mapdata-gemini-agy-sends-list = Gemini (agy) sends the list and the project content it needs to Google (not through Claude Proxy Guard)
mapdata-gemini-agy-sends-list-unix = Gemini (agy) sends the list and the project content it needs to Google
mapdata-codex-sends-list-project = Codex sends the list and the project content it needs to OpenAI
mapdata-runs-list = { $displayName } runs the list
mapdata-claude-code-sends-plan = Claude Code sends the plan and the project content it needs to Anthropic, through Proxy Guard
mapdata-claude-code-sends-plan-unix = Claude Code sends the plan and the project content it needs to Anthropic
mapdata-gemini-agy-sends-plan = Gemini (agy) sends the plan and the project content it needs to Google (not through Claude Proxy Guard)
mapdata-gemini-agy-sends-plan-unix = Gemini (agy) sends the plan and the project content it needs to Google
mapdata-codex-sends-plan-project = Codex sends the plan and the project content it needs to OpenAI
mapdata-carries-out-plan = { $displayName } carries out the plan
mapdata-text = { $label } ({ $agentName })
mapdata-map-empty = The map is empty

## Change orders: how to change, and what for
action-optimize = Improve this part
action-change = Change how it works
action-before = Add a step before
action-after = Add a step after
action-config = Change interface settings
action-remove = Remove
action-ask = Ask first
goal-accurate = More accurate
goal-faster = Faster
goal-cheaper = Cheaper
goal-steadier = Steadier
goal-lighter = Lighter on resources
goal-maintainable = Easier to maintain

## Tasks
tasks-read-tasks-again = Read the tasks again
tasks-phases = Phases
tasks-you = You
tasks-pick-task = Pick a task
tasks-task-s-progress-its = The task's progress, its evidence and what you need to decide show here.
tasks-no-tasks-yet = No tasks yet
tasks-in-do-list-tick = In the to-do list, tick items and choose Review and dispatch. Once you confirm, the task shows here.
tasks-open-do-list = Open the to-do list
tasks-couldn-t-read-tasks = Couldn't read the tasks: { $error }
tasks-project-has-no-tasks = This project has no tasks yet.
tasks-text = { $count ->
    [one] 1 task
   *[other] { $count } tasks
}
tasks-waiting-for-you = Waiting for you ({ $count })
tasks-in-progress = In progress
tasks-waiting-for-you-2 = Waiting for you
tasks-finished = Finished
tasks-older-task = Older task
tasks-record-only = Record only
tasks-requirement = Requirement: { $goal }{ $wanted }
tasks-round = Round { $n }
tasks-text-2 = { $title } ({ $more ->
    [one] 1 more
   *[other] { $more } more
})
tasks-text-3 = { $id } { $card }{ $origin }
tasks-waiting-for-you-3 = , waiting for you: { $title }
tasks-text-4 = , { $more ->
    [one] 1 more
   *[other] { $more } more
}
tasks-back-task-list = Back to the task list
tasks-round-2 = Round { $attempt }
tasks-open-task-worktree-in = Open the task worktree in VS Code
tasks-open-in-file-explorer = Open in File Explorer
tasks-worktree-folder-no-longer = The worktree folder no longer exists.
tasks-copy-worktree-path = Copy worktree path
tasks-worktree-path-copied = Worktree path copied
tasks-task-questions-map-proposals = Task questions, map proposals and functions to place
tasks-hand-over-phase = Hand over the phase…
tasks-send-back-start-new = Send back and start a new round…
tasks-copy-task-summary = Copy task summary
tasks-external-tracker-reference = External tracker reference…
tasks-past-task-records = Past task records
tasks-more-task-actions = More task actions
tasks-from-requirement-version = From a requirement · version { $version }
tasks-task-does = This task does:{" "}
tasks-older-task-2 = This is an older task
tasks-you-can-see-its = You can see its record and its current changes, but it can't go on from here.
tasks-now = Now
tasks-no-new-action-yet = No new action yet
tasks-step-quick-runs-end = This step is quick and runs to the end; it can't be stopped halfway.
tasks-what-do-now = What to do now
tasks-who-s-next-which = Who's next and which button to press are written here. Every step waits for your go-ahead.
tasks-stopping = Stopping…
tasks-stop-keep-worktree = Stop and keep the worktree
tasks-check-unfinished-runs = Check unfinished runs
tasks-start-new-round = Start a new round…
tasks-review-what-will-be = Review what will be merged
tasks-revert-merge = Revert this merge…
tasks-first-prepares-revert-commit = First prepares a revert commit for you to review; the target branch changes only after you confirm
tasks-go = Go to { $next }
tasks-start = Start { $provider }
tasks-start-independent-review = Start independent review
tasks-review-by-hand = Review manually
tasks-review-by-hand-2 = Review manually
tasks-phase-s-usage = This phase's usage: { $text }
tasks-review-you = Review: you
tasks-review = Review: { $job } ({ $checker })
tasks-review-2 = Review: { $checker }
tasks-phase = Phase { $role } { $state }, { $duty }
tasks-text-5 = { $role }: { $duty }
tasks-changed-files = Changed files
tasks-no-changes = No changes
tasks-text-6 = { $n ->
    [one] 1 file
   *[other] { $n } files
}
tasks-none-out-bounds = { $files }, none out of bounds
tasks-some-out-bounds = { $files }, some out of bounds
tasks-running = Running
tasks-not-yet = Not yet
tasks-passed = Passed
tasks-sent-back = Sent back
tasks-waiting-for-your-review = Waiting for your review
tasks-not-reviewed-yet = Not reviewed yet
tasks-progress = Progress
tasks-check = Check
tasks-setup = Setup
tasks-activity = Activity
tasks-no-records-yet = No records yet
tasks-pages = { $pages } pages
tasks-text-7 = { $log ->
    [one] 1 entry
   *[other] { $log } entries
}
tasks-delivery-note = Delivery note
tasks-delivered = Delivered
tasks-not-delivered-yet = Not delivered yet
tasks-review-evidence = Review evidence
tasks-red-lines = Red lines
tasks-text-8 = { $total ->
    [one] Passed
   *[other] All { $total } passed
}
tasks-passed-2 = { $passed } of { $total } passed
tasks-check-failed = Check failed
tasks-checking = Checking
tasks-not-checked-yet = Not checked yet
tasks-required-tests = Required tests
tasks-text-9 = { $count ->
    [one] 1 test
   *[other] { $count } tests
}
tasks-item-by-item-review = Item-by-item review
tasks-steps-compared = Steps compared
tasks-not-compared-yet = Not compared yet
tasks-comparing = Comparing
tasks-outside-plan = { $count ->
    [one] 1 step
   *[other] { $count } steps
} outside the plan
tasks-all-within-plan = All within the plan
tasks-frozen-settings = Frozen settings
tasks-set-at-dispatch-they = Set at dispatch; they don't change
tasks-not-passed = Failed
tasks-not-relevant-phase = Not relevant to this phase
tasks-can-t-be-verified = Can't be verified
tasks-no-verdict-yet = No verdict yet
tasks-needs-reason-at-sign = Needs a reason at sign-off
tasks-reason-written = Reason written
tasks-verdict-missing = Verdict missing
tasks-text-10 = { $count ->
    [one] Checked
   *[other] All { $count } checked
}
tasks-checked = { $done } of { $count } checked
tasks-task-has-no-item = This task has no item-by-item review: it came from a hand-written to-do, a technical plan or a version from before the upgrade. Sign-off looks only at each phase's review verdict.
tasks-when-does-item-pass = When does an item pass?
tasks-item-passes-when-at = An item passes when at least one phase judges it passed and no phase judges it failed. If every phase judges it not relevant or can't verify it, sign-off needs a written reason.
tasks-item = Item { $key }
tasks-no-phase-has-given = No phase has given a verdict yet.
tasks-text-11 = { $role }: { $verdictLabel }{ $v }
tasks-after-delivery-compares-steps = After delivery, this compares the steps the plan meant to change with the steps actually changed.
tasks-comparing-steps-actually-changed = Comparing the steps actually changed…
tasks-find-step-on-map = Find this step on the map
tasks-none = None.
tasks-clear-marks-on-map = Clear the marks on the map
tasks-see-these-steps-on = See these steps on the map
tasks-what-if-steps-outside = What if steps outside the plan changed?
tasks-steps-changed-outside-plan = Steps changed outside the plan are only a hint and don't stop sign-off; changing files that shouldn't be changed still counts against the red lines.
tasks-item-2 = Item { $key }: { $text }
tasks-why-item-can-be = Why this item can be signed off without verification
tasks-these-items-weren-t = These items weren't verified; sign-off needs a reason
tasks-write-reason-sign-off = Write the reason and sign off
tasks-every-phase-judged-not = Every phase judged it not relevant or couldn't verify it. Sign-off needs a written reason, which goes into the task record.
tasks-latest = Latest
tasks-newer = Newer
tasks-older = Older
tasks-earliest = Earliest
tasks-page = Page { $page } of { $pages }
tasks-waiting-for-first-action = Waiting for the first action record
tasks-text-12 = 
    { $moreFiles ->
    [one] 1 more file
   *[other] { $moreFiles } more files
}
tasks-see-raw-data = See raw data { $facts }
tasks-only-first-2-000 = Only the first 2,000 characters are shown.
tasks-read-worktree-changes = Read the worktree changes
tasks-see-phase-s-changes = See the phase's changes
tasks-files-phase-delivered = The files this phase delivered
tasks-changes-are-read-once = The changes are read once the run is over.
tasks-reading-actual-changes-since = Reading the actual changes since dispatch…
tasks-no-changes-2 = No changes.
tasks-text-13 = { $changes ->
    [one] 1 more file
   *[other] { $changes } more files
}
tasks-phase-hasn-t-delivered = This phase hasn't delivered yet.
tasks-text-14 = { $count ->
    [one] 1 changed file
   *[other] { $count } changed files
}
tasks-passed-3 = Passed
tasks-sent-back-2 = Sent back
tasks-round-3 = { $who } · round { $attempt }
tasks-phase-hasn-t-been = This phase hasn't been reviewed yet.
tasks-reason-for-passing-or = Reason for passing or sending back
tasks-say-what-you-checked = Say what you checked, or what needs to change
tasks-i-ve-checked-under = I've checked the { $t ->
    [one] file
   *[other] { $t } files
} under “Changed files”
tasks-choose-verdict = Choose a verdict
tasks-verdict-for-item = Verdict for item { $key }
tasks-basis-what-you-looked = Basis: what you looked at and how you judged
tasks-basis-for-item = Basis for item { $key }
tasks-mark-rest-as-passed = Mark the rest as passed, on the reason above
tasks-pass-by-hand = Pass manually
tasks-send-back-by-hand = Send back manually
tasks-read-worktree-changes-first = Read the worktree changes first. A manual review only counts for what you've seen.
tasks-check-changes-first-then = Check the changes first, then tick the box above.
tasks-every-acceptance-condition-needs = Every acceptance condition needs a verdict and a basis.
tasks-fill-in-reason-first = Fill in the reason first.
tasks-one-item-was-judged = One item was judged as failed, so this phase can only be sent back.
tasks-checking-task-s-evidence = Checking the task's evidence…
tasks-red-lines-are-checked = The red lines are checked once this step is done.
tasks-no-required-tests-were = No required tests were set at dispatch.
tasks-tests-can-be-seen = Tests can be seen and run once this step is done.
tasks-couldn-t-read-test = Couldn't read the test results.
tasks-reading-test-results = Reading test results…
tasks-exit-code = Exit code { $code }
tasks-report = Report { $getFileName }
tasks-archmap-s-own-map = This is Coevon's own map check; it runs by itself at review, with no command to fill in.
tasks-saved-command-contains-credentials = The saved command contains credentials, so it isn't shown here. You can run the original command, or type a complete new one to replace it.
tasks-program = Program
tasks-for-example-python = For example, python
tasks-arguments = Arguments
tasks-for-example-m-pytest = For example, -m pytest -q
tasks-time-limit-in-seconds = Time limit in seconds
tasks-program-2 = Program ({ $name })
tasks-arguments-2 = Arguments ({ $name })
tasks-time-limit-in-seconds-2 = Time limit in seconds ({ $name })
tasks-save-run = Save and run
tasks-enter-program-s-name = Enter the program's name or its full path.
tasks-can-t-find-program = Can't find the program "{ $name }". Give its full path, or install it first.
tasks-arguments-have-unmatched-quote = The arguments have an unmatched quote; please check them.
tasks-at-most-512-arguments = At most 512 arguments, none too long and none with a null character.
tasks-run-again = Run again
tasks-tests-can-only-run = Tests can only run .exe programs directly. For a .cmd script such as npm, enter node as the program and the script it runs as the argument.
tasks-program-must-be-inside = The program must be inside the project folder, or given with its full path.
tasks-text-15 = { $provider } · { $reviewModel } · { $s }
tasks-role = Role
tasks-implementation = Implementation
tasks-text-16 = { $provider } · { $model } · { $s }
tasks-review-3 = Review
tasks-delivered-first = Delivered first
tasks-allowed-files = Allowed files
tasks-frozen-at-dispatch-they = Frozen at dispatch; they don't change while it runs.
tasks-see-frozen-prompt-settings = See the frozen prompt and settings
tasks-update-note = Update note
tasks-commit-message = Commit message
tasks-apply-map-update = Apply the map update
tasks-apply-confirmed-map-update = Apply the confirmed map update
tasks-commit-merge-update-external = Commit the merge and update the external map
tasks-commit-fast-forward-merge = Commit and fast-forward merge
tasks-confirm-commit-fast-forward = Confirm the commit and fast-forward merge
tasks-fill-in-message-first = Fill in the message first.
tasks-target-branch = Target branch { $target }
tasks-merges-only-what-was = Merges only what was reviewed
tasks-applies-only-confirmed-map = Applies only the confirmed map update
tasks-text-17 = { $count ->
    [one] 1 changed file
   *[other] { $count } changed files
}
tasks-external-map-updated-too = The external map is updated too
tasks-external-map = External map
tasks-original-backed-up-task = The original is backed up to the task folder first.
tasks-see-map-changes = See the map changes
tasks-cancel-merge = Cancel merge
tasks-revert-merge-2 = Revert this merge
tasks-can-t-revert-now = Can't revert now
tasks-text-18 = { $when }  { $subject }
tasks-these-files-were-changed = These files were changed again after the merge. Deal with those changes first, then revert.
tasks-changes-target-branch = Changes the target branch
tasks-revert-commit-added-on = A revert commit is added on the target branch, putting the files below back as they were before the merge. Uncommitted changes in the workspace aren't touched.
tasks-merge-put-back-before = The merge is put back to before it happened. Uncommitted changes in the workspace aren't touched.
tasks-put-back = { $count ->
    [one] 1 file is
   *[other] { $count } files are
} put back
tasks-external-map-also-goes = The external map also goes back to its version from before the merge; the current file is saved aside first.
tasks-revert-commit-will-say = The revert commit will say:{" "}
tasks-revert-commit-ordinary-commit = The revert commit is an ordinary commit. If you need to later, Git can revert it again.
tasks-why-you-re-reverting = Why you're reverting (goes into the task log)
tasks-for-example-after-release = For example: after release, the refund page showed the wrong thing
tasks-why-you-re-reverting-2 = Why you're reverting
tasks-confirm-reverting-merge = Confirm reverting this merge
tasks-merge-was-reverted = This merge was reverted
tasks-write-why-you-re = Write why you're reverting first.
tasks-usage = Usage: { $line }
tasks-why-start-new-round = Why start a new round
tasks-say-what-needs-change = Say what needs to change. This goes to the next round's agent.
tasks-send-back-start-new-2 = Send back and start a new round
tasks-new-round = New round
tasks-worktree-its-changes-are = The worktree and its changes are kept. The last round's delivery and review stay only as records; it has to be delivered and reviewed again.
tasks-limits-for-new-round = Limits for the new round: leave them to keep them, change them to set new ones, clear them for no limit.
tasks-no-limit = No limit
tasks-leave-empty-for-no = Leave empty for no limit
tasks-most-actions = Max actions
tasks-most-minutes = Max minutes
tasks-agent-hand-over = Agent to hand over to
tasks-model-hand-over = Model to hand over to
tasks-reasoning-effort = Reasoning effort
tasks-model-default = Model default
tasks-why-hand-over = Why hand over
tasks-hand-over-phase-2 = Hand over phase · { $role }
tasks-confirm-hand-over = Confirm hand-over
tasks-pass-phase-another-agent = Pass this phase to another agent to continue. The reason and what's handed over go into the task record; the review stays the same.
tasks-tracker-name = Tracker name
tasks-task-number-or-link = Task number or link
tasks-or-paste-reference-json = Or paste the reference JSON
tasks-external-tracker-reference-2 = External tracker reference
tasks-save-reference = Save reference
tasks-import-json = Import JSON
tasks-reference-kept-only-on = The reference is kept only on this computer and isn't synced online. Coevon's own records always decide the review verdict.
tasks-task-record = Task record
tasks-copy = Copy
tasks-copied-what-s-shown = Copied what's shown
tasks-reading = Reading…
tasks-text-19 = {" "}and { $count ->
    [one] 1 more
   *[other] { $count } more
}
tasks-default-effort = Default effort

## Kit
kit-working = Working
kit-by-hand = Manual
effort-minimal = Minimal
effort-low = Low
effort-medium = Medium
effort-high = High
effort-xhigh = Extra high
effort-max = Max
kit-you-implement = You implement
kit-implements = { $who } implements
kit-you-review = you review
kit-reviews = { $who } reviews
kit-job-reviews = { $job } ({ $checker }) reviews
kit-duty-sep = ,{" "}
# Words a role's name holds, to pick its icon: the back end, design or the front end, the user.
role-word-backend = Back end
role-word-design = design
role-word-user = User
# The built-in roles (assets/team.json), shown in the person's language; a project that renames one keeps its words.
team-role-backend = Back end
team-role-design = Lead design, front end
team-duty-backend = Back end and implementation: business code, tests, builds, and the deployment and its record once review passes. Doesn't change the front end or make product calls for the user. Rigor goes into proof, fixes and records: a problem a check finds is fixed by default, or let through with a mark; work stops only where what is sent can't be taken back, and no gates are added "just in case". After a change, records it on the map with touched and record; when the stages, steps or interfaces need dividing differently, says so in the delivery note, and lead design changes the map's structure.
team-duty-design = Overall structure and how the steps are divided (the architecture map), the front end, and handoff documents for the back end; reviews every delivery from the back end, with only two outcomes: "Passed" or "Sent back, with a change order". Doesn't change back-end code directly: what the back end needs to change is written up as a change order for it.

## Run overlay
run-workspace = This workspace
run-task = Task "{ $named }"
run-task-2 = A task
run-text = { $join }: { $text }
run-in-plan-changed = In the plan, changed
run-in-plan-not-changed = In the plan, not changed
run-changed-outside-plan = Changed outside the plan
run-workspace-2 = { $agent } · this workspace
run-task-3 = { $agent } · task "{ $of }"
run-reading = Reading
run-waiting-for-review = Waiting for review
run-not-passed = Failed
run-can-t-tell = Can't tell
run-tests-pass = Tests pass
run-tests-fail = Tests fail
run-tests-expired = Tests out of date
run-running = Running
run-waiting = Waiting
run-sent-back-redo = Sent back to redo
run-passed-review = Passed review
run-done = Done
run-ran-end-no-verdict = Ran to the end, no verdict
run-stopped = Stopped
run-failed = Failed
run-merged = Merged
run-running-2 = Running
run-done-2 = Done
run-waiting-2 = Waiting
run-created = Created
run-inputs-outputs = Inputs and outputs
run-what-takes-in-hands = What it takes in and hands out, formats and limits
run-invariants = Invariants
run-conditions-must-hold-at = Conditions that must hold at all times
run-performance-budget = Performance budget
run-limits-on-time-memory = Limits on time, memory and number of calls
run-things-must-never-do = Things it must never do
run-approved-difference = Approved difference{" "}
run-general-delivery-standard = { $key } · general delivery standard
run-new-step-stage = New step { $id } (stage { $field }): { $field2 }
run-new-interface-module = New interface module { $id }: { $field }
run-retire-step-moved = Retire step { $id }, moved to { $field }
run-stage-s-handoff-becomes = Stage { $field }'s handoff becomes: { $field2 }
run-text-2 = { $flag }{ $field } { $field2 } → { $field3 }
run-text-3 = : { $label }
run-kind = Kind { $kind }
run-group = Group { $group }
run-code = Code{" "}
run-modules = Modules{" "}
run-via = Via{" "}
run-depends-on = Depends on{" "}
run-proposal-needs-at-least = A proposal needs at least one difference
run-difference-has-no-key = A difference has no key
run-difference-key-has-spaces = Difference key { $key } has spaces at the start or end
run-difference-key-used-twice = Difference key { $key } is used twice
run-operation-in-change-isn = The operation "{ $op }" in change { $key } isn't recognized
run-change-has-content-isn = Change { $key } has content that isn't recognized: { $join }
run-difference-has-no-id = Difference { $key } has no id
run-difference-s-id-has = Difference { $key }'s id has spaces at the start or end
run-difference-in-use-or = Difference { $key }: { $id } is in use or retired
run-difference-isn-t-valid = Difference { $key }: { $id } isn't a valid stage or step id
run-difference-has-no-title = Difference { $key } has no title
run-difference-has-no-what = Difference { $key } has no what
run-difference-new-step-needs = Difference { $key }: a new step needs a code location
run-difference-isn-t-valid-2 = Difference { $key }: { $id } isn't a valid module id
run-difference-has-no-name = Difference { $key } has no name
run-difference-code-location-can = Difference { $key }: a code location can't be empty
run-difference-code-location-must = Difference { $key }: the code location must be inside the source root ({ $reference })
run-difference-doesn-t-say = Difference { $key } doesn't say which step to retire (id)
run-difference-step-can-t = Difference { $key }: step { $id } can't be retired
run-difference-handoff-refers-stage = Difference { $key }: the handoff refers to a stage that doesn't exist
run-difference-has-no-handoff = Difference { $key } has no handoff label
run-difference-needs-both-ends = Difference { $key } needs both ends of the flow, from and to
run-difference-remove-must-be = Difference { $key }: remove must be yes or no
run-difference-unknown-kind-flow = Difference { $key }: unknown kind of flow { $group }
run-difference-several-differences-change = Difference { $key }: several differences change the same flow
run-difference-depends-on-must = Difference { $key }: depends_on must be a list of non-empty text
run-difference-refers-difference-doesn = Difference { $key } refers to a difference that doesn't exist
run-difference-retirement-destination-doesn = Difference { $key }: the retirement destination doesn't exist or is retired
run-difference-via-must-be = Difference { $key }: via must be a list of non-empty text
run-difference-modules-must-be = Difference { $key }: modules must be a list of non-empty text
run-difference-refers-interface-module = Difference { $key } refers to an interface module that doesn't exist
run-difference-flow-refers-something = Difference { $key }: the flow refers to something that doesn't exist or is retired
run-difference-flow-remove-doesn = Difference { $key }: the flow to remove doesn't exist
run-remove = Remove{" "}
run-add = Add{" "}
run-loop = loop
run-jump = jump

panels-step-by-step-review = Step-by-step review

## Run panels
panels-agent-says = { $agent } (agent says)
panels-asked = { $who } asked · { $join }
panels-task = {" "}· task "{ $of }"
panels-or-write-your-own = Or write your own answer
panels-write-answer = Write an answer
panels-answer-write-into-map = Answer, and write it into the map history
panels-you-picked-option-also = You picked an option and also wrote an answer; your own answer is used. Clear the box to use the option.
panels-pick-option-first-or = Pick an option first, or write your own answer.
panels-open-map-first = Open a map first.
panels-writing-map-history = Writing to the map history…
panels-map-history = the map history
panels-map-history-task = the map history of task "{ $of }"
panels-written-from-now-on =
    Written to { $where }: { $answer }
    From now on this decision shows when you look up { $join } with where, and on any redo.
panels-not-written-map = Not written to the map:{" "}
panels-edit-as-form = Edit as form
panels-edit-json = Edit JSON
panels-difference-key-key = Difference key (key)
panels-keys-differences-depends-on = Keys of differences it depends on (optional, one per line)
panels-stage-stage = Stage (stage)
panels-step-id-id = Step id (id)
panels-title-title = Title (title)
panels-what-does-what = What it does (what)
panels-code-locations-one-per = Code locations (one per line)
panels-modules-involved-optional-one = Modules involved (optional, one per line)
panels-module-id-id = Module id (id)
panels-name-name = Name (name)
panels-kind-optional-kind = Kind (optional, kind)
panels-group-optional-group = Group (optional, group)
panels-what-does-optional-what = What it does (optional, what)
panels-code-locations-optional-one = Code locations (optional, one per line)
panels-via-modules-optional-one = Via modules (optional, one per line)
panels-step-id-retire-id = Step id to retire (id)
panels-moved-destination = Moved to (destination)
panels-kind-flow-group = Kind of flow (group)
panels-from-from = From (from)
panels-text = To (to)
panels-label-label = Label (label)
panels-remove-existing-flow-remove = Remove the existing flow (remove)
panels-entry-empty = This entry is empty
panels-entry-has-undefined-operation = This entry has an undefined operation or special fields; keep editing it as JSON.
panels-json-can-t-be = The JSON can't be read; fix it before switching back to the form: { $message }
panels-use-entry = Use this entry
panels-entry-can-t-be = This entry can't be read, so nothing changed: { $message }
panels-map-difference-proposal = Map difference proposal { $name }
panels-version = {" "}· version { $version }
panels-submitted-on = { $who } submitted · on { $join }
panels-approve = Approve
panels-reject = Reject
panels-restore-original-proposal = Restore the original proposal
panels-reading-map-proposal-s = Reading the map of the proposal's task…
panels-can-t-approve = Can't approve:{" "}
panels-every-difference-has-been = Every difference has been deleted; choose Restore the original proposal or Reject.
panels-text-2 = { $key }  { $describe }
panels-edit = Edit
panels-delete = Delete
panels-edit-entry = Edit this entry
panels-take-entry-out-proposal = Take this entry out of the proposal
panels-entry-edited-dashed-lines = Entry { $index } edited and the dashed lines on the map updated; approval uses the edited content.
panels-entry = Entry { $index }: { $err }
panels-one-entry-taken-out = One entry taken out and the dashed lines on the map updated; approval leaves it out.
panels-approving = Approving…
panels-rejecting = Rejecting…
panels-sent-waiting-for-result = Sent; waiting for the result…
panels-not-sent-what-you = Not sent; what you filled in is still here.
panels-approved-proposal-added-do = Approved proposal { $name } ({ $count ->
    [one] 1 entry
   *[other] { $count } entries
}) and added it to the to-do list; review checks each one was carried out.
panels-rejected-proposal-version-won = Rejected proposal { $name }; this version won't go into the to-do list.
panels-not-approved = Not approved:{" "}
panels-not-rejected = Not rejected:{" "}
panels-can-t-read-map = Can't read the map of the proposal's task:{" "}
panels-proposal-s-original-content = The proposal's original content is restored, and so are the dashed lines on the map.
panels-log = Log
panels-call-trace = Call trace
panels-serial = Serial
panels-can-capture = CAN capture
panels-write-file-path-first = Write the file path first.
panels-file-must-be-in = The file must be in the workspace { $repo }.
panels-path-can-t-contain = The path can't contain "..".
panels-no-evidence-attached-yet = No evidence attached yet.
panels-from = From { $who }
panels-not-known-which-commit = {" "}· not known which commit it belongs to
panels-attach-evidence-file = Attach an evidence file
panels-file-in-workspace-such = A file in the workspace, such as logs/run.log
panels-kind = Kind
panels-attach = Attach
panels-map-no-longer-has = The map no longer has module { $module }.
panels-attaching = Attaching…
panels-attached-refreshing-evidence-list = Attached to { $module }; refreshing the evidence list.
panels-not-attached = Not attached:{" "}
panels-text-3 = { $count ->
    [one] 1 item passed.
   *[other] All { $count } items passed.
}
panels-items-didn-t-pass = { $failed } of { $count } items didn't pass or couldn't be judged, so this delivery hasn't fully passed
panels-steps-didn-t-pass = ; the steps that didn't pass are marked red on the map and the flow.
panels-content-changed = Content changed
panels-moved = Moved
panels-can-t-be-found = Can't be found
panels-ambiguous-needs-confirming = Ambiguous, needs confirming
panels-needs-another-check = Needs another check
panels-out-scope = Out of scope
panels-map-changes = Map changes
panels-check-again = Check again
panels-work-out-again-from = Work it out again from the task worktree's current code
panels-task-s-map-compared = This task's map, compared with dispatch
panels-code-locations-all-still = The code locations all still match.
panels-changed-code-locations = Changed code locations ({ $count })
panels-implementation-changed = Implementation changed
panels-signature-changed = Signature changed
panels-calls-changed = Calls changed
panels-moved-2 = Moved
panels-text-4 = { $ownerId }{ $anchorId }  { $anchorStatus }
panels-steps-modules-changed = Steps and modules changed:{" "}
panels-out-scope-these-files = Out of scope: these files are outside the allowed set — { $join }
panels-no-new-functions-off = No new functions off the map.
panels-new-functions-off-map = New functions off the map ({ $count })
panels-into-step = Into a step…
panels-write-function-into-chosen = Write this function into the chosen step's code locations (in the task's map, merged with the delivery)
panels-not-part-flow = Not part of the flow
panels-mark-as-not-part = Mark as not part of the flow: later map changes and touched won't list it again
panels-marking-as-not-part = Marking { $code } as not part of the flow…
panels-adding = Adding { $code } to { $step }…
panels-marked-as-not-part = Marked as not part of the flow: { $code }. Later map changes and touched won't list it again.
panels-added-s-in-task = Added to { $step }: { $code }. It's in the task's map and merges with the delivery.
panels-not-written-task-s = Not written to the task's map:{" "}
panels-checking-task-worktree = Checking the task worktree…
panels-couldn-t-read-map = Couldn't read the map changes:{" "}

## Chat
chat-ask = Ask
chat-technical-plan = Technical plan
chat-requirement = Requirement
chat-show-every-conversation-in = Show every conversation in this project
chat-new-conversation = New conversation
chat-message-draft = Message draft
chat-add-project-file-or = Add a project file (or type @path)
chat-open-commands-or-type = Open commands (or type / in an empty draft)
chat-see-what-will-be = See what will be sent
chat-what-agent-gets-time = What the agent gets this time
chat-send = Send
chat-send-read-only-ctrl = Send read-only (Ctrl+Enter)
chat-stop = Stop
chat-conversation = Conversation
chat-say-how-plan-should = Say how the plan should change
chat-ask-about-project-answers = Ask about this project; answers are read-only and change no files
chat-say-how-you-d = Say how you'd like to change it, and get a technical plan
chat-in-your-own-words = In your own words: who needs to get what done
chat-text = { $providerName } · { $c } · { $effortName }
chat-choose-model = { $providerName } choose a model · { $effortName }
chat-model-settings = Model settings: { $full }
chat-choose-read-only-agent = Choose the read-only agent, model and reasoning effort
chat-neighbors = Neighbors
chat-past-decisions = Past decisions
chat-file = File
chat-other = Other
chat-what-agent-gets-time-2 = What the agent gets this time: { $count ->
    [one] 1 item
   *[other] { $count } items
}, { $size }
chat-gets-what-s-listed = { $who } gets what's listed below and this conversation. It can also read files in this repository, but can't change them.
chat-gets-only-what-s = { $who } gets only what's listed below and this conversation; it can't read files or run commands.
chat-once-you-pick-steps = Once you pick steps or files, each one is listed here with its size.
chat-looks-like-secret = Looks like a secret
chat-no-steps-or-files = No steps or files selected.
chat-in-all-limit-over = { $size } in all, limit { $size2 }. Over the limit nothing is cut; it isn't sent.
chat-message-body-draft-last = The message body is the draft and the last four rounds of this conversation; a plan being revised adds the previous version; a requirement adds the roles available and the map's ids and names.
chat-attachment-looks-like-holds = An attachment looks like it holds a secret
chat-has-what-looks-like = { $join } has what looks like a key or password. Once sent to an agent it can't be taken back. Send anyway?
chat-send-anyway = Send anyway
chat-start-new-conversation = Start a new conversation?
chat-reply-being-written-will = The reply being written will stop. The old conversation and any unsent draft are kept.
chat-stop-start = Stop and start
chat-remove-from-context = Remove { $step } from the context
chat-remove-file = Remove file { $file }
chat-add-selected-steps-context = Add the selected steps to the context
chat-revising-current-plan-write = Revising the current plan; write your feedback.
chat-cancel-feedback = Cancel feedback
chat-path-within-project = Path within the project
chat-project-file = Project file
chat-pick-file-map-knows = Pick a file the map knows, or type another path in the project.
chat-read-only-agent = Read-only agent
chat-model = Model
chat-refresh-models = Refresh models
chat-waiting-for-reply = Waiting for a reply
chat-ask-about-project = Ask about this project
chat-answers-look-only-at = Answers use only what you provide and don't change any files.
chat-see-plan-first-then = See the plan first, then decide whether to change
chat-pick-steps-add-them = Pick steps and add them to the context; a plan can go straight to the to-do list.
chat-start-from-business-goal = Start from the business goal
chat-you-ll-see-goal = You'll see the goal, the flow and the acceptance conditions first. Nothing is dispatched until you confirm.
chat-earlier = Earlier
chat-later = Later
chat-asked-for = Asked for { $requested }
chat-dispatched = Dispatched
chat-text-2 = { $name } { $state }{ $task }
chat-model-service-says-round = The model service says this round used this model
chat-chose = Chose { $requested }
chat-model-service-didn-t = The model service didn't say which model it used; this is the one you chose
chat-not-finished = Not finished
chat-version = { $t } · version { $version }
chat-copy-original-text = Copy original text
chat-original-text-copied = Original text copied
chat-business-goal = Business goal
chat-how-people-will-use = How people will use it
chat-what-counts-as-done = What counts as done
chat-past-versions-are-for = Past versions are for reference only.
chat-round-s-usage = This round's usage: { $line }
chat-give-feedback = Give feedback
chat-move-do = Move to to-do
chat-plan-has-no-work = This plan has no work items assigned to roles, so there's nothing to move to the to-do list.
chat-technical-breakdown = Technical breakdown
chat-alternatives = Alternatives
chat-differences-between-versions = Differences between versions
chat-what-was-sent = What was sent
chat-requested-model = Requested model { $requested } · { $t }
chat-selected-steps = Selected steps{"  "}
chat-attachments = Attachments{"  "}
chat-run-evidence = Run evidence
chat-records-looked-at = Records looked at
chat-find-on-map = Find { $id } on the map
chat-item-isn-t-tied = This item isn't tied to a step on the map yet.
chat-after-adding-do-list = After adding it to the to-do list, fill in the files it may change.
chat-add-only-item-do = Add only this item to the to-do list
chat-version-same = This version is the same.
chat-choose-model-2 = Choose a model
chat-default-reasoning-effort = Default reasoning effort
chat-current-plan = Current plan
chat-past-plan = Past plan
chat-effort = Effort { $name }

## Map layout
layout-main-path = Main path
layout-off-main-path = Off the main path
layout-interface-modules = Interface modules
layout-used-by-no-step = Used by no step

## Map
graph-exit = Exit
graph-text = { $kind }: { $label }
graph-used-by = { $name } ({ $kind })
    { $what }
    Used by { $count ->
    [one] 1 step
   *[other] { $count } steps
}
graph-run-evidence-attached-see = 
    { $evidenceCount ->
    [one] 1 piece
   *[other] { $evidenceCount } pieces
} of run evidence attached; see them in the properties pane or on the Interfaces page
graph-draft-worked-out-from =
    {""}
    Draft: worked out from the code, not reviewed yet
graph-click-select-whole-stage =
    {""}
    Click to select the whole stage
graph-state = State:{" "}
graph-review = Review { $resultLabel }: { $checkLabel } · { $reason }
graph-not-passed-in-all = {" "}({ $failedCount } not passed in all)
graph-code-changed-so-old = : the code changed, so old results don't count as passing
graph-click-question-mark-answer = { $count ->
    [one] 1 open question
   *[other] { $count } open questions
}; click the question mark to answer
graph-link = Link
graph-text-2 = { $laneLabel } · { $count ->
    [one] 1 step
   *[other] { $count } steps
}
graph-parallel = {" "}· parallel
graph-draft-not-reviewed-yet = {" "}· draft, not reviewed yet
graph-progress = Progress:{" "}
graph-progress-agent-says = Progress (agent says):{" "}
graph-step-has-uncommitted-changes = This step has uncommitted changes in the workspace; click to see which functions changed
graph-changed = Changed
graph-click-answer = { $id } · { $count ->
    [one] 1 open question
   *[other] { $count } open questions
}; click to answer
graph-expired = Out of date
graph-open-questions = { $id } { $title } · open questions
graph-map-difference-proposal-waiting = Map difference proposal waiting for approval { $name }
graph-version = {" "}· version { $ver }
graph-with-unapproved-edits = {" "}(with unapproved edits)
graph-submitted-by = Submitted by { $who }
graph-fix-before-can-be = { $issues ->
    [one] 1 problem
   *[other] { $issues } problems
} to fix before it can be approved; click to see why
graph-click-edit-approve-or = Click to edit, approve or reject
graph-new-step-invalid-stage = New step (invalid stage)
graph-new-interface = New interface { $id }
graph-retired-moved = Retired, moved to { $field }
graph-handoff-becomes = Handoff becomes: { $field }
graph-new-loop = New loop
graph-new-jump = New jump
graph-text-3 = :{" "}
graph-via = {" "}· via { $short }
graph-shared = {" "}· shared, { $used ->
    [one] 1 step
   *[other] { $used } steps
}
graph-text-4 = {" "}· { $used ->
    [one] 1 step
   *[other] { $used } steps
}
graph-receive-read = Receive / read
graph-write = Write
graph-call = Call
graph-configure = Configure
graph-changed-2 = Changed
graph-not-passed = Failed
graph-waiting-for-you = Waiting for you
graph-not-dispatched-yet = Not dispatched yet
graph-not-finished = Not finished
graph-reverted = Reverted
graph-state-unknown = State unknown
graph-requirement = Requirement: { $goal }
graph-version-2 = version { $version }
graph-step-also-part = This step is also part of { $more ->
    [one] 1 more requirement
   *[other] { $more } more requirements
}
graph-click-see-step-s =
    {""}
    Click to see this step's history
graph-open-questions-2 = Open questions
graph-claimed-agent-says = Claimed (agent says)
graph-proposals-waiting-for-approval = Proposals waiting for approval
graph-preview-reach = Preview of the reach
graph-only-outside-agents-in = Only outside agents in this workspace
graph-only-task = Only task "{ $named }"
graph-only-one-task = Only one task
graph-requirement-2 = Requirement:{" "}

## Main window
main-search = Search
main-clear-search-trace-selection = Clear the search, trace and selection
main-map-flow-interfaces-do = Map, flow, interfaces, to-do, changes; with the strict workflow on, also tasks
main-repo-group-s-repositories = The repo group's repositories, by number
main-find-in-repo-group = Find in the repo group: every repository's stages, steps and interfaces
main-back-previous-or-next = Back to the previous or next map you opened, across repositories too; when drilled in, up one level
main-move-between-steps = Move between steps
main-open-or-close-current = Open or close the current page's sections
main-shift-arrow-keys-shift = Shift+arrow keys / Shift+click
main-select-run-flow = Select a run of the flow
main-ctrl-click-ctrl-space = Ctrl+click / Ctrl+Space
main-add-selection-one-at = Add to the selection one at a time
main-select-whole-stage = Select the whole stage
main-trace-downstream-upstream = Trace downstream / upstream
main-add-do-list-in = Add to the to-do list; in the chat, send
main-copy-ticked-do-items = Copy the ticked to-do items
main-show-or-hide-right = Show or hide the right pane
main-open-another-map = Open another map
main-read-map-again = Read the map again
main-move-between-search-content = Move between search, content and the right pane
main-shift-f10-menu-key = Shift+F10 / Menu key
main-context-menu = Context menu
main-map-drag-wheel = Map: drag / wheel
main-pan-shift-wheel-sideways = Pan (Shift+wheel sideways)
main-map-ctrl-wheel-0 = Map: Ctrl+wheel, + / -, 0
main-zoom-fit-window = Zoom, fit to window
main-map-double-click-empty = Map: double-click empty space
main-fit-window = Fit to window
main-zoom-fit-window-2 = Zoom { $text }, fit to window
main-reading-again-failed-so = Reading again failed, so this is still what was shown before: { $message }
main-map-updated = Map updated { $version }
main-map-version = Map version { $version }
main-match-code = ⚠ { $count ->
    [one] 1 place doesn't
   *[other] { $count } places don't
} match the code
main-map-file-changed-was = The map file changed and was read again.
main-pick-folder-with-code = Pick the folder with the code
main-see-sample-project = See the sample project
main-open-map-file-kept = Open a map file stored separately…
main-start-from-project = Start from a project
main-pick-folder-with-code-2 = Pick the folder with the code: its map opens if it has one; if not, one is drafted from the code, without a model, for you to review.
main-map-can-t-be = This map can't be opened
main-file-wasn-t-changed = The file wasn't changed. Fix it and choose Reload, or open another project.
main-open-another-project = Open another project…
main-project = Project: { $folderName }
main-copy-map-file-s = Copy the map file's location
main-map-file-location-copied = Map file location copied
main-reason = Reason: { $problem }
main-text = { $traceName } { $count }
main-no = No { $traceName }
main-text-2 = { $count ->
    [one] 1 match
   *[other] { $count } matches
}
main-no-2 = { $join }{ $sel }: no { $traceName }.
main-copied-change-order-for = Copied the change order for { $label }; paste it to your agent.
main-file-not-found = File not found: { $path }
main-can-t-open = Can't open: { $message }
main-trace-downstream = Trace downstream
main-trace-upstream = Trace upstream
main-add-do-list = Add to the to-do list
main-copy-ids = Copy ids
main-copied = Copied: { $label }
main-how-use = How to use…
main-add-new-project = Add to a new project…
main-open-code = Open code
main-show-in-flow = Show in the flow
main-show-on-map = Show on the map
main-show-in-interfaces = Show in Interfaces
main-select-use = Select the { $count ->
    [one] step
   *[other] { $count } steps
} that use it
main-code-repository =
    { $label }
    Code repository { $repo }
main-others = {" "}and others

## Interfaces
modules-text = { $name }, { $kind }
modules-run-evidence-latest = Run evidence: { $count ->
    [one] 1 piece
   *[other] { $count } pieces
} · latest { $formatLabel } { $time }
modules-run-evidence = { $title } ({ $id }) · run evidence ({ $count ->
    [one] 1 piece
   *[other] { $count } pieces
})
modules-pick-module-in-list = Pick a module in the list first, then see or attach evidence.
modules-run-evidence-kept-by = Run evidence of { $title } ({ $id }): kept by time and by the commit it belongs to; open one to see its text.
modules-module-run-evidence = Module run evidence
modules-text-2 = { $count ->
    [one] 1 pin
   *[other] { $count } pins
}
modules-interrupts = Interrupts { $join }
modules-dma = DMA { $join }
modules-via = Via { $join }
modules-text-3 = { $count ->
    [one] 1 step
   *[other] { $count } steps
}: { $join }{ $users }
modules-id-required = ID (required)
modules-for-example-uart-debug = For example, uart-debug, payment-api
modules-module-id-required = Module ID, required
modules-name-required = Name (required)
modules-for-example-debug-serial = For example, debug serial port, payment API
modules-module-name-required = Module name, required
modules-kind-optional = Kind (optional)
modules-for-example-serial-port = For example, serial port, API service, database
modules-module-kind-optional = Module kind, optional
modules-group-optional = Group (optional)
modules-for-example-leave-empty = For example, { $join }; leave empty for "Other"
modules-leave-empty-for-other = Leave empty for "Other"
modules-module-group-optional = Module group, optional
modules-what-does-optional = What it does (optional)
modules-what-module-offers-who = What this module offers and who uses it
modules-module-description-optional = Module description, optional
modules-code-locations-optional-one = Code locations, optional: one path per line, relative to the map's source root, or file:symbol
modules-paths-relative-map-s = Paths relative to the map's source root (for this map, the repository root), written as file or file:symbol.
modules-paths-relative-map-s-2 = Paths relative to the map's source root { $root }/, written as file or file:symbol; drivers/uart.c means { $root }/drivers/uart.c.
modules-related-steps-optional = Related steps (optional)
modules-related-steps-pick-any = Related steps; pick any
modules-related-steps-optional-picked = Related steps (optional, { $count } picked)
modules-map-has-no-steps = The map has no steps yet.
modules-add-module = Add module
modules-add = Add
modules-adding = Adding…
modules-map-s-open-has = The map that's open has changed, so this form won't write any more. Close it and add again in the new map.
modules-enter-module-id = Enter the module ID.
modules-module-id-can-t = The module ID can't contain spaces.
modules-map-already-has-module = The map already has a module or step with ID { $id }; pick another.
modules-enter-module-name = Enter the module name.
modules-code-locations-must-be = Code locations must be paths relative to the map's source root, not absolute or with ..: { $trim }
modules-not-added = Not added: { $message }

## Drill
drill-lines-are-calls-worked = The lines are calls worked out from the code; nobody has reviewed them.
drill-where-you-are = Where you are
drill-reading-code-again = {" "}· reading the code again
drill-couldn-t-read-level = Couldn't read this level
drill-try-again = Try again
drill-reading-code = Reading the code…
drill-first-time-takes-few = The first time takes a few seconds; after that, moving between levels is instant.
drill-text = { $join } · { $at }
drill-agent-changing = An agent is changing it
drill-function = Function { $shortName }, { $where }
drill-text-2 = , { $changed }
drill-enter-see-what-calls = . Enter to see what it calls
drill-lines =
    { $str }
    { $str2 } lines { $int }–{ $int2 }
drill-uses-interfaces =
    {""}
    Uses interfaces: { $modules }
drill-text-3 = { $str }  { $where }
drill-enter = Enter { $str }
drill-lines-are-calls-worked-2 = The lines are calls worked out from the code; nobody has reviewed them
drill-glow-agent-changing = Glow: an agent is changing it
drill-green-frame-uncommitted-changes = Green frame: uncommitted changes
drill-no-functions-found = No functions found
drill-worked-out-from-code = { $n ->
    [one] 1 function
   *[other] { $n } functions
} · worked out from the code
drill-from = From { $id }
drill-previous-step-enter = Previous step { $id } { $title }; enter it
drill-text-4 = To { $id }
drill-next-step-enter = Next step { $id } { $title }; enter it
drill-whole-file = Whole file · { $int ->
    [one] 1 function
   *[other] { $int } functions
}
drill-file-enter = File { $fileName }, { $int ->
    [one] 1 function
   *[other] { $int } functions
}; enter it
drill-function-can-t-be = This function can't be found in the code
drill-function-can-t-be-2 = { $title }: this function can't be found in the code; this place on the map needs updating
drill-with-name = { $title }: { $count } with this name
drill-functions-are-named-pick = { $count } functions are named { $title }; pick one to enter
drill-text-5 = { $count ->
    [one] 1 function
   *[other] { $count } functions
}
drill-text-6 = { $files ->
    [one] 1 file
   *[other] { $files } files
}
drill-step-has-no-code = This step has no code location
drill-worked-out-from-code-2 = {" "}· worked out from the code
drill-more-not-drawn = ; { $more } more not drawn
drill-stage-has-not-drawn = This stage has { $more ->
    [one] 1 more function
   *[other] { $more } more functions
} not drawn; enter one of its steps to see all of its functions.
drill-file-has-not-drawn = This file has { $more ->
    [one] 1 more function
   *[other] { $more } more functions
} not drawn; you can reach them from the functions that call them.
drill-step-has-no-code-2 = This step has no code location down to a function.
drill-no-step-uses-yet = No step uses it yet
drill-used-by-worked-out = Used by { $list ->
    [one] 1 step
   *[other] { $list } steps
} · { $total ->
    [one] 1 function
   *[other] { $total } functions
} · worked out from the code
drill-calls = Calls it
drill-common = Common: { $names }{ $common }
drill-called-from-many-places = { $count ->
    [one] 1 common function it calls
   *[other] { $count } common functions it calls
}: called from many places, so folded. Open to pick one to enter
drill-calls-2 = It calls
drill-library-functions-or-code = { $outside ->
    [one] 1 more call goes
   *[other] { $outside } more calls go
} to library functions or code outside this project, not drawn.
drill-who-calls = Who calls it
drill-nobody-found-calling = Nobody found calling it
drill-what-calls = What it calls
drill-calls-no-function-in = It calls no function in this project
drill-uses = Uses { $name }
drill-enter-interface-see-functions = Enter interface { $name } to see the functions that use it
drill-function-has-no-recorded = This function has no recorded calls; only its code can be seen.
drill-code-only-no-calls = Code only, no calls
drill-called-from-calls-worked = Called from { $callerCount ->
    [one] 1 place
   *[other] { $callerCount } places
} · calls { $calleeCount } · worked out from the code
drill-tests = Tests · { $count }
drill-folded-open-pick-one = { $count ->
    [one] 1 test
   *[other] { $count } tests
} ({ $verb }), folded. Open to pick one to enter
drill-or = {" "}or{" "}
drill-maybe = Maybe { $names }
drill-function-may-be-code = The function ({ $verb }) may be { $names }; the code has several with this name, pick one to enter
drill-more-not-drawn-2 = { $more } more not drawn.
drill-brief-more = { $more } more
drill-evidence = Call evidence · { $count }
drill-unverified = Excluded { $count } unverified matches
drill-rust-module = The module path points to this definition. The call was added.
drill-rust-macro = This name is used as a macro here. A function call could not be confirmed.
drill-rust-method = This is a method on an object. A free function with the same name may be unrelated.
drill-cross-language = The two languages differ. No link between them was confirmed.
drill-call-site = View call site
drill-definition = View definition
drill-brief-outside-calls = { $outside ->
    [one] { $outside } call to library or external code
   *[other] { $outside } calls to library or external code
    }
drill-more = {" "}and { $count } more

## Dispatch review
review-back-do = Back to to-do
review-dispatch-review-sheet = Dispatch review sheet
review-branch = { $count ->
    [one] 1 to-do item
   *[other] { $count } to-do items
} · { $count2 ->
    [one] 1 role
   *[other] { $count2 } roles
} · branch { $branch }
review-checking-permissions-on-computer = Checking permissions on this computer…
review-check-again = Check again
review-confirm-create-tasks = Confirm and create tasks
review-limits-for-each-round = Limits for each round
review-what-happens-at-limit = What happens at a limit?
review-when-one-reached-round = When one is reached, the round stops and comes back to you: give another round, review it as it is, or stop. Leave empty for no limit. Every agent counts actions and minutes.
review-deal-with-first = { $count ->
    [one] 1 problem
   *[other] { $count } problems
} to deal with first
review-checking-permissions-on-computer-2 = Checking permissions on this computer
review-step-sends-no-model = This step sends no model request.
review-permission-check-passed-on = Permission check passed on this computer
review-freezing-only-creates-separate = Freezing only creates separate worktrees and starts no model. You start implementation and review yourself in Tasks.
review-scope-complete = The scope is complete
review-checking-permissions-on-computer-3 = Checking permissions on this computer next; this step sends no model request.
review-items-picked = Items picked
review-agent-can-t-implement = This agent can't implement
review-how-review-works = How review works
review-implementing-agent = Implementing agent
review-how-s-reviewed = How it's reviewed
review-review-model = Review model
review-review-effort = Review effort
review-who-reviews = Who reviews
review-you = You
review-reviewing-role = { $name }: reviewing role
review-choose-or-type-model = Choose or type a model
review-order = Sequence
review-what-s-sent = What's sent
review-role-may-change-only = This role may change only the ticked files; going outside them is stopped by the red lines.
review-no-files-pick-go = No files to pick. Go back to the to-do list and add the files this item may change.
review-no-required-tests-add = No required tests. Add them here if needed; the commands are set in Tasks.
review-test-name-for-example = Test name, for example billing-check
review-add-required-test = { $name }: add a required test
review-only-one-role-so = Only one role, so no order to arrange.
review-once-ticked-role-starts = Once ticked, this role starts only after that role delivers.
review-implementation = Implementation · { $provider } · { $model }
review-at-start-gets-work = At the start it gets: the work to do, the files it may change, its role, the steps and the previous phase's delivery note. It changes things only in this task's own worktree.
review-see-implementation-prompt-will = See the implementation prompt that will be frozen
review-copy-prompt = Copy prompt
review-prompt-copied = Prompt copied
review-review-by-hand = Review · manual
review-you-look-at-delivery = You look at the delivery note, the changes and the required test results on this computer. Nothing goes to a model.
review-review = Review · { $provider } · { $reviewModel }
review-at-review-gets-phase = At review it gets: the phase's goal, the steps, the code, the delivery note and the required test results.
review-looks-at-code-directly = Looks at the code directly: Codex reads the current code; before it starts, the background service has confirmed it can't change anything.
review-sees-only-what-s = Sees only what's sent: also the business goal, the files it may change and the actual changes (including the chosen map changes); it can't open the code folder.

## Map entry
entry-repository-already-has-map = This repository already has a map; it's open.
entry-read-code-draft-map = Read the code and draft a map
entry-open-map = Open the map
entry-make-map-for-repository = Make a map for the repository
entry-repository-reads-code-only = Repository: { $repo }. Reads the code only and calls no model; the map is kept in Coevon's own data folder and nothing is written into the repository.
entry-another-dialog-still-open = Another dialog is still open; close it, then make the map.
entry-text = { $names }…
entry-something-unexpected-happened-didn = Something unexpected happened and it didn't finish. The reason is in the log.
entry-background-service-isn-t = The background service isn't connected, so no map can be made now. Try again once it reconnects.
entry-stopped-no-map-was = Stopped; no map was made.
entry-stopping = Stopping…
entry-stopped-word = Stopped
entry-read-again = Read again
entry-stage-now = { $stage } · { $time }
entry-stage-listing = Listing the files
entry-stage-reading = Reading the code
entry-stage-unreadable = Finding the file that can't be read
entry-stage-relating = Gathering functions and calls
entry-stage-drafting = Drafting the map
entry-stage-checking = Checking the map
entry-stage-unreadable-why = The code reader failed on one file; finding which one. It is then left out, and next time straight away.
entry-background-service-disconnected-map = The background service disconnected and the map wasn't made. Try again once it reconnects.
entry-map-wasn-t-made = The map wasn't made.
entry-map-wasn-t-made-2 = The map wasn't made; the reason is in the messages.
entry-map-was-made-but = The map was made but couldn't be opened. You can open it from Open the map.
entry-keep-in-background = Continue in background
entry-can-keep-working = You can close this dialog and keep working. When the map is ready, a message at the top of the window lets you open it and your current project stays in view.
entry-drafting-pill = Drafting map
entry-show-progress = Show progress
entry-draft-ready-pill = Map ready
entry-draft-empty-what = { $name } · No functions could be mapped. The map has no steps yet.
entry-draft-failed-pill = Map creation failed
entry-draft-ready-announce = The map for { $name } is ready. Open it from the top of the window.
entry-drafting-what = { $name } · { $stage }
entry-draft-ready-what = { $name } · { $stages ->
    [one] 1 stage
   *[other] { $stages } stages
}, { $steps ->
    [one] 1 step
   *[other] { $steps } steps
}
entry-from-map-you-can = , reaching { $covered } out of { $files ->
    [one] { $files } project-owned source file
   *[other] { $files } project-owned source files
}
entry-draft-made-was-worked = Draft made: { $stages ->
    [one] 1 stage
   *[other] { $stages } stages
}, { $steps ->
    [one] 1 step
   *[other] { $steps } steps
}{ $share }. It was worked out from the code and nobody has reviewed it yet.
entry-no-function-in-code = No function in the code could be drawn into the map.
entry-map-with-no-steps = { $why } A map with no steps yet was made; an agent can draw it.
entry-not-made-reason-in = Not made. The reason is in the messages at the bottom of the window.
entry-didn-t-succeed = Didn't succeed
entry-text-2 = { $name }  { $word }
entry-draw-architecture-map-was = "Draw the architecture map" was added to the to-do list.
entry-have-agent-draw-map = Have an agent draw the map
entry-map-has-no-steps = This map has no steps yet
entry-draft-from-code-or-agent = You can draft it from the code without a model, usually in under a minute (a few minutes for a large project), or have an agent draw it.
entry-draft-from-code = Draft from the code
entry-agent-reads-code-architecture = An agent reads the code the architecture-map way and draws the stages, steps and interfaces. When done it comes back as a map update for you to review; it takes effect once you do.
entry-map-drawing-work-in = The map-drawing work is in the to-do list
entry-once-you-review-dispatch = Once you review and dispatch it, an agent starts drawing. When done it comes back as a map update for you to review, and the stages and steps show here.
entry-map-being-drawn = The map is being drawn
entry-once-agent-finishes-you = Once an agent finishes and you've reviewed it, the stages and steps show here.
entry-see-progress = See progress
entry-background-service-isn-t-2 = The background service isn't connected, so nothing can be dispatched now. Try again once it reconnects.
entry-nothing-fix-yet-have = Nothing to fix yet. Have an agent draw the map first.
entry-map-drawing-work-already = The map-drawing work is already under way; see progress
entry-map-fixing-work-already = The map-fixing work is already under way; see progress
entry-have-agent-fix-map = Have an agent fix the map
entry-update-map-was-added = "Update the map" was added to the to-do list; it changes only these steps that don't match the code.
entry-more =
    {""}
    …and { $shown } more
entry-see-which-ones = See which ones
entry-match-code = { $count ->
    [one] 1 place on the map doesn't
   *[other] { $count } places on the map don't
} match the code
entry-usually-function-was-renamed = Usually a function was renamed, moved to another file or deleted. Have an agent change only these steps; when done it comes back as a map update for you to review.

## Sample project
sample-sample-project-click-try = This is a sample project; click and try anything. It opens as it was next time.
sample-sample-project-couldn-t = The sample project couldn't be opened: { $message }

## Activity
activity-can-t-read-task = Can't read the task's map: { $message }
activity-window-has-closed-open = This window has closed; open it again.
activity-changed-functions-not-on = Changed functions not on the map
activity-no-changed-functions-are = No changed functions are off the map right now.
activity-put-each-function-into = Put each function into a step, or say it belongs to no step. The result is written in the task's map and merges with the delivery.
activity-no-open-questions-map = No open questions, map proposals or functions to place.
activity-task-s-own-map = This task's own map
activity-current-project-s-map = The current project's map
activity-checking-current-content = Checking the current content…
activity-read-only = Read-only
activity-waiting-for-your-answer = Waiting for your answer
activity-asked = { $agent } asked · { $join }
activity-write-your-own-answer = Write your own answer
activity-waiting-for-approval = Waiting for approval
activity-reading-map-proposal = Reading the map of the proposal…
activity-for-now-can-only = For now it can only be seen, not approved.
activity-approved = Approved
activity-rejected = Rejected
activity-state = State { $kind }
activity-s-in-do-list = It's in the to-do list.
activity-add-do-list-again = Add to the to-do list again
activity-choose-where-belongs = Choose where it belongs…
activity-belongs-no-step = Belongs to no step
activity-where-belongs = Where { $code } belongs
activity-confirm = Confirm
activity-confirm-where-belongs = Confirm where { $code } belongs
activity-confirm-belongs-no-step = Confirm it belongs to no step?
activity-once-confirmed-map-stops = Once confirmed, the map stops asking to place this function.
activity-worth-look = Worth a look

## Roles and agents
team-new-dispatches-use-these = New dispatches use these settings first. You can still change them in the dispatch review; tasks already frozen aren't affected.
team-restore-default = Restore default
team-go-back-map-s = Go back to the map's settings
team-restore-default-2 = { $name }: restore default
team-couldn-t-read-activity = Couldn't read the activity: { $message }
team-refresh = Refresh
team-workspace-has-no-agent = This workspace has no agent activity yet.
team-task = Task "{ $of }"
team-steps = Steps{"  "}
team-actual-model-can-t = Actual model  can't be checked
team-model-agent-reports = Model the agent reports  { $reportedModel }
team-model-configured = Model configured  { $configuredModel }
team-unverified = Not verified

## Activity
activity-unknown-source = Unknown source

## Map updates
mapupdate-copied-order-for-agent = Copied the order for the agent. Once the agent hands in its changes, they're listed one by one above the map, and you decide which to keep.
mapupdate-map-update-agent-handed = The map update the agent handed in didn't pass the check
mapupdate-drop = Drop it
mapupdate-delete-map-update-map = Delete this map update; the map stays as it is
mapupdate-agent-handed-in-map = The agent handed in a map update: { $count ->
    [one] 1 change
   *[other] { $count } changes
}
mapupdate-look-before-deciding-which = Look before deciding which to keep; anything you don't accept won't touch the map. After accepting, the map still has to pass the check.
mapupdate-be-accepted = { $count ->
    [one] 1 can't
   *[other] { $count } can't
} be accepted: { $refused }
mapupdate-go-through-them = Go through them
mapupdate-accept-all = Accept all
mapupdate-accept-every-change = Accept every change
mapupdate-drop-all = Drop all
mapupdate-keep-none-them-map = Keep none of them; the map stays as it is
mapupdate-map-update = Map update
mapupdate-all-map-updates-are = All map updates are dealt with.
mapupdate-agent-withdrew-map-update = The agent withdrew this map update.
mapupdate-none = (none)
mapupdate-before = Before
mapupdate-after = After
mapupdate-accept = Accept
mapupdate-accept-2 = Accept: { $title }
mapupdate-drop-2 = Drop
mapupdate-drop-3 = Drop: { $title }

## Drilling in
drillin-lines = lines { $int }–{ $int2 }
drillin-line = line { $int }
drillin-reply-being-written-ask = A reply is being written. Ask about this function once it finishes or you stop it.
drillin-about-function = About function { $str } ({ $str2 } { $lines }):{" "}
drillin-copied-change-order-for = Copied the change order for { $str }; paste it to your agent.
drillin-function-isn-t-in = This function isn't in any step of the map, so it can't go into the to-do list; copy the change order and hand it to an agent directly.
drillin-function = Function { $str } ({ $str2 } { $lines }): { $note }
drillin-added-do-list = Added to the to-do list.
drillin-path-too-long-click = This path is too long. Click the path bar to go back to an earlier level, then go down again.
drillin-file-can-t-be = This file can't be found any more; it may have moved.

## Drafts
draft-aside-tests = Tests
draft-aside-examples = Examples
draft-aside-others = Other people's code
draft-aside-docs = Documentation
draft-aside-generated = Generated code
draft-aside-build = Build scripts
draft-left-root = (the repository's top folder)
draft-unreadable-root = the repository's top folder
draft-whole-map-marked-as = The whole map is marked as reviewed and no longer marked as a draft.
draft-stages-marked-as-reviewed = Stages { $join } marked as reviewed.
draft-map-s-steps-reach = Of the project’s own source files, the map’s steps reach { $covered } out of { $files } ({ $files2 }%). Tests, examples and third-party libraries are excluded.{" "}
draft-not-reviewed-yet = { $count ->
    [one] 1 stage
   *[other] { $count } stages
} not reviewed yet.{" "}
draft-draft-worked-out-from = Draft: worked out from the code, not reviewed yet
draft-open-step-see-its = { $left }{ $reach }Open a step to see its functions and source.
draft-where-doesn-t-reach = Where it doesn't reach
draft-see-which-code-map = See which code the map doesn't reach, and what was left off the map as tests and examples
draft-have-agent-improve = Have an agent improve it
draft-copy-order-for-your = Copy an order for your agent: name things, write descriptions, adjust the stages; each change comes back to you to review
draft-all-reviewed = All reviewed
draft-mark-whole-map-as = Mark the whole map as reviewed; it's no longer marked as a draft
draft-about-draft = About the draft
draft-map-s-steps-reach-2 = The map's steps reach every source file.
draft-files-calls-don-t = Files the calls don't reach
draft-text = { $dir } · { $files ->
    [one] 1 file
   *[other] { $files } files
}
draft-not-listed = { $count ->
    [one] 1 more folder
   *[other] { $count } more folders
} not listed.
draft-not-drawn-into-map = Not drawn into the map
draft-text-2 = { $why }: { $files ->
    [one] { $files } file
   *[other] { $files } files
}
draft-draw-them-in-add = To draw them in, add steps to the map, or have an agent improve the map.
draft-place = { $name } in { $top }
draft-inventory = Counts use the source file inventory. Of the { $indexed } files with functions, steps list { $anchored } directly and reach another { $via } through direct calls.
draft-without-functions = Files with no indexed function ({ $count })
draft-unreached-functions = Files with functions outside the call paths ({ $count })
draft-reach-counts = The percentage counts how many of the project’s own source files that define functions can be reached from map steps. It excludes tests, examples, third-party libraries, documentation, generated code, build scripts and unreadable files.
draft-unreadable-in = { $top } · { $count ->
    [one] 1 file
   *[other] { $count } files
}
draft-unreadable = { $count ->
    [one] One file couldn't be read and was skipped
   *[other] { $count } files couldn't be read and were skipped
}. Both counts exclude unreadable files ({ $where }).{" "}
draft-unreadable-title = Files that couldn't be read
draft-unreadable-why = The code reader stops on these files, so the map leaves them out for now. The files themselves weren't changed.

## Background service
hostui-draft-still-running = Still drafting the map for { $name }
hostui-closing-stops-draft = Closing stops the draft. An unfinished map will be discarded.
hostui-copied = Copied
hostui-checked = Checked { $fromUnixTimeMilliseconds }
hostui-not-checked-yet = Not checked yet
hostui-click-check-again = Click to check again
hostui-check-again = { $text }, check again
hostui-can-t-watch-agent = Can't watch agent activity; it still refreshes when you come back to the window: { $message }
hostui-added-do-list-in = Added to the to-do list ({ $host ->
    [one] 1 item
   *[other] { $host } items
} in all).
hostui-reply-being-written-ask = A reply is being written. Ask about the selection or raise a requirement once it finishes or you stop it.
hostui-nothing-waiting-for-you = Nothing waiting for you
hostui-when-something-needs-your = When something needs your decision, it's listed here.
hostui-still-running = { $count ->
    [one] 1 task is
   *[other] { $count } tasks are
} still running
hostui-reply-still-being-written = A reply is still being written
hostui-close-anyway = { $what }; close anyway?
hostui-closing-stops-agents-first = Closing stops the agents first. Task files and the changes so far are kept; you can start a new round later to go on.
hostui-stop-close = Stop and close

## Flow
flow-requirement = { $id } { $title }, requirement: { $reqText }
flow-text = { $count ->
    [one] 1 question
   *[other] { $count } questions
}
flow-tests-expired-code-changed = Tests out of date: the code changed, so old results don't count as passing
flow-tests-failed-some-bound = Tests failed: some bound tests failed or errored
flow-tests-passed-all-bound = Tests passed: all bound tests pass on the current code
flow-parallel = Parallel
flow-hands-out = Hands out { $handoff }
flow-off-main-path = {" "}(off the main path)

## Selection
selection-ask-about-selection-read = Ask about the selection; read-only, no task is made
selection-raise-requirement = Raise a requirement
selection-raise-requirement-about-selection = Raise a requirement about the selection; the agent comes back with a plan you can dispatch
selection-add-do-list-ctrl = Add to the to-do list (Ctrl+Enter)
selection-copy-change-order-ctrl = Copy change order (Ctrl+C)
selection-clear-selection = Clear selection
selection-actions-on-selection = Actions on the selection
selection-trace = Trace { $text }

## Activity strip
strip-task-activity = Task activity
strip-background-service-disconnected = The background service disconnected
strip-reconnect = Reconnect
strip-reconnect-then-check-tasks = Reconnect, then check the tasks' state
strip-stop-keep = Stop and keep
strip-stop-round-changes-so = Stop this round; the changes so far are kept
strip-running = { $count ->
    [one] 1 task
   *[other] { $count } tasks
} running
strip-waiting-for-you = { $count ->
    [one] 1 task
   *[other] { $count } tasks
} waiting for you
strip-switch-task = { $text }, switch task

## Engine
engine-installation-incomplete-archmap-exe = The installation is incomplete: coevon.exe is missing. Please reinstall.
engine-reading-map-failed-engine = Reading the map failed: the engine returned nothing.
engine-map-data-can-t = The map data can't be read: { $message }
engine-map-switched = The map was switched; open it again.
engine-unknown-map-edit = Unknown map edit
engine-open-map-workspace-question = Open the map of the workspace the question is in first.
engine-open-map-workspace-proposal = Open the map of the workspace the proposal is in first.
engine-map-file-not-found = Map file not found: { $mapPath }
engine-map-engine-can-t = The map engine can't start.
engine-map-operation-failed-exit = The map operation failed (exit code { $exitCode })

## Background service link
host-installation-incomplete-archmap-host = The installation is incomplete: coevon-host.exe is missing. Please reinstall.
host-background-service-can-t = The background service can't start. Close the window and open it again; if that doesn't help, reinstall.
host-background-service-isn-t = The background service isn't responding. Close the window and open it again.
host-window-background-service-are = The window and the background service are different versions. Please reinstall.
host-background-service-quit-as = The background service quit as soon as it started. Close the window and open it again; if that doesn't help, reinstall.
host-background-service-disconnected-s = The background service disconnected; it's not known whether this step went through. Reconnect, then check the task's state.
host-background-service-quit = The background service quit: { $detail }
host-background-service-quit-2 = The background service quit.
host-background-service-isn-t-2 = The background service isn't connected; please reconnect.
host-background-service-disconnected-so = The background service disconnected, so this step wasn't sent. Reconnect and try again.

## Changes view
diff-previous-page-changes = Previous page of changes
diff-next-page-changes = Next page of changes
diff-only-first-48-kib = Only the first 48 KiB of changes are shown. See everything in VS Code.
diff-from-line = From line { $value }
diff-new-file = {" "}(new file)
diff-deleted = {" "}(deleted)
diff-was = {" "}(was { $line })
diff-binary-file-content-not = Binary file, content not shown

## Rich text
markdown-long-so-only-first = This is long, so only the first { $maxLines } lines are shown. Copy the original to see all of it.
markdown-image-not-loaded = [Image: { $alt }, not loaded]
markdown-text = { $text } ({ $target })
markdown-open-link-in-browser = Open this link in the browser?
markdown-copy-code = Copy code
markdown-code-copied = Code copied

## Waiting for you
decisions-task = Task
decisions-agent-question = Agent question
decisions-map-proposal = Map proposal
decisions-plan = Plan
decisions-limit-reached = Limit reached
decisions-deal-with = To deal with
decisions-involves = Involves{" "}
decisions-more = {" "}and { $count } more

## Tags
tags-pinned = Pinned
tags-open = Open
tags-closed = Closed
tags-alt = { $open } (Alt+{ $index })
tags-close = Close
tags-open-2 = Open
tags-unpin = Unpin “{ $name }”
tags-pin-so-stays-open = Pin “{ $name }” so it stays open when other sections open

## Notifications
notify-waiting-for-you-new = Waiting for you: { $count } new, { $count2 } in all
notify-waiting-for-you = Waiting for you: { $count ->
    [one] 1 item
   *[other] { $count } items
}
notify-waiting-for-you-nothing = Waiting for you: nothing
notify-something-new-waiting-for = Something new is waiting for your decision ({ $count } in all)
notify-new-things-are-waiting = { $count } new things are waiting for your decision ({ $count2 } in all)
notify-open-archmap-see = Open Coevon to see it

## Tips
tips-click-step-try = Click a step to try it
tips-right-pane-says-what = The right pane says what it does, where its code is and what changing it would reach.
tips-once-selected = After selecting a step or interface
tips-you-can-ask-what = You can ask what it does or raise a requirement for it.

## App
app-something-went-wrong-in = Something went wrong in the window; tasks aren't affected. The reason is in the log and you can keep going; if it keeps happening, restart Coevon

## Pane splitter
splitter-resize-right-pane = Resize the right pane

## Rich text
markdown-no-description = no description

## Words named in XAML
pane-chat = Chat and plans
pane-close = Close the right pane
pane-close-tip = Close the right pane (Ctrl+I)
zoom-out = Zoom out
zoom-out-tip = Zoom out (-)
zoom-fit-tip = Fit to window (0)
zoom-in = Zoom in
zoom-in-tip = Zoom in (+)
flow-answer-tip = Open to answer
flow-changed-tip = This step has uncommitted changes in the workspace
modules-tab = Modules
modules-kind-environment-variable = Environment variables
modules-kind-external-http = External HTTP
modules-kind-external-address = External addresses
modules-kind-external-service = External services
modules-kind-http-client = HTTP clients
modules-kind-public-interface = External interfaces
modules-kind-http-service = HTTP services
modules-kind-database = Databases
modules-kind-database-table = Database tables
modules-kind-data = Data
modules-kind-peripheral = Peripherals
modules-kind-host-extension = Host extension points
modules-kind-mcp = MCP servers
modules-kind-cli = CLI entry points
modules-kind-script = Scripts
modules-kind-workflow = Development workflow
modules-kind-plugin-entry = Plugin entry points
modules-kind-device-tree = Device tree nodes
modules-kind-service = Services
modules-kind-process = Processes
modules-kind-background = Background contexts
modules-kind-extension-context = Extension contexts
modules-kind-content-script = Content scripts
modules-kind-extension-page = Extension pages
modules-kind-browser-api = Browser APIs
modules-kind-host-api = Host APIs
modules-kind-site-access = Site access
modules-kind-command = Commands
modules-kind-extension-host = Extension hosts
modules-kind-view = Views
modules-kind-custom-editor = Custom editors
modules-kind-settings = Settings
modules-kind-config = Configuration
modules-kind-language = Languages
modules-kind-shortcut = Keyboard shortcuts
modules-kind-plugin-class = Main plugin classes
modules-kind-main-thread = Main thread
modules-kind-ui = User interface
modules-kind-agent-extension = Agent extensions
modules-kind-slash-command = Slash commands
modules-kind-subagent = Subagents
modules-kind-hook = Hooks
modules-kind-clock = Clocks
modules-kind-system = System
modules-kind-interrupt-controller = Interrupt controllers
modules-kind-serial = Serial ports
modules-kind-flash = External flash
modules-kind-storage = Storage
modules-kind-timer = Timers
modules-kind-ethernet = Ethernet
modules-kind-memory-card = Memory cards
modules-kind-external-memory = External memory
modules-kind-audio = Audio
modules-kind-display = Display
modules-kind-camera = Cameras
modules-kind-watchdog = Watchdog timers
modules-kind-rtc = Real-time clocks
modules-kind-compute = Compute units
modules-kind-middleware = Middleware
modules-kind-debug-timebase = Debug and time base
modules-pins-tab = Pin table
modules-attach-evidence = Attach evidence
modules-attach-evidence-tip = Attach a log, call trace, serial capture or CAN capture to the selected module
modules-add-module-tip = Write an interface module into the map by hand
modules-evidence-tip = Select a module to see its evidence below and in the properties pane
modules-pin = Pin
modules-signal = Signal
modules-mode = Mode
modules-module = Module
modules-none-yet = No interface modules yet
modules-none-said = The peripherals, outside services and databases the program touches are listed here. You can add one by hand first.

## How a step relates to a module (the map's own words)
how-receive = receives
how-read = reads
how-write = writes
how-configure = configures
how-use = uses
how-interrupt = interrupt

## Next steps
guide-stopping-waiting-for-wrap = Stopping; waiting for it to wrap up
guide-wait-for-finish-you = Wait for it to finish; you can stop it if needed
guide-wait-for-step-finish = Wait for this step to finish
guide-activity-log-follows-every = The activity log follows every action. The task can't be changed while it runs.
guide-first-check-run-didn = First check the run that didn't end normally
guide-program-running-has-quit = The program running it has quit, so the worktree may hold half-done work. Once checked, decide whether to start a new round.
guide-you-can-start = You can start { $after }
guide-once-started-agent-can = AI works in a copy. Changes outside the allowed files block integration. You can stop at any time and keep the work.
guide-next-start = Next: start { $after }
guide-choose-phase-then-start = Choose this phase, then start implementation.
guide-review = Review { $after }
guide-look-at-red-lines = Look at the red lines, the delivery note and the changes first, then review.
guide-next-review = Next: review { $after }
guide-choose-phase-then-review = Choose this phase, then review.
guide-write-reason-start-new = Write the reason and start a new round
guide-after-stopping-round-can = After stopping, the round can't go on where it was; the worktree's changes are kept.
guide-see-why-was-sent = See why it was sent back and start a new round
guide-review-evidence-says-what = The review evidence says what didn't pass. Say what to change, then start a new round.
guide-review-what-will-be = Review what will be merged
guide-every-phase-passed-review = Every phase passed review. The merge review verifies the review receipt first; nothing is committed until you confirm.
guide-nothing-committed-target-branch = Nothing is committed and the target branch isn't changed until you confirm.
guide-deal-with-reason-then = Deal with the reason, then review again
guide-not-merged-into-target = Not merged into the target branch yet. Once you've dealt with the reasons below, you can review and confirm the same content again.
guide-see-what-was-found = See what was found wrong after the merge
guide-code-already-on-target = The code is already on the target branch. See the reason and deal with it soon.
guide-nothing-for-you-do = Nothing for you to do
guide-revert-has-been-checked = The revert has been checked; you can look back at it in the activity log.
guide-records-evidence-are-kept = Records and evidence are kept; you can look back at them any time.

## Activity log
tl-service = Service
tl-action-background-service-recorded = An action the background service recorded
tl-actual-changes-background-service = The actual changes the background service checked with Git
tl-compiler = Compiler
tl-what-compiler-reported = What the compiler reported
tl-action-you-confirmed = An action you confirmed
tl-agent-says = Agent says
tl-what-agent-said-about = What the agent said about itself; the background service didn't check it
tl-unnamed-action = Unnamed action
tl-running-command = Running a command
tl-ran-command = Ran a command
tl-changing-files = Changing files
tl-calling-tool = Calling a tool
tl-called-tool = Called a tool
tl-used-tool = Used a tool
tl-searching-web = Searching the web
tl-searched-web = Searched the web
tl-model-working = The model is working
tl-tool-request-blocked = Tool request blocked
tl-refused = Refused
tl-succeeded = Succeeded
tl-failed-exit-code = Failed · exit code { $code }
tl-run-s-usage = This run's usage
tl-limit-reached-round-stopped = Limit reached; this round stopped
tl-round-s-phase-limits = This round's phase limits were updated
tl-dispatch-confirmed-scope-prompts = Dispatch confirmed; scope and prompts frozen
tl-required-test-command-saved = Required test command saved
tl-implementation-started = Implementation started
tl-checked-changed = Checked: { $files_count ->
    [one] 1 file
   *[other] { $files_count } files
} changed
tl-phase-delivered = Phase delivered
tl-review-done = Review done
tl-review-interrupted = Review interrupted
tl-required-test-started = Required test started
tl-required-test-finished = Required test finished
tl-didn-t-pass-exit = Failed · exit code { $code }
tl-no-result = No result
tl-required-test-expired = Required test out of date
tl-required-test-interrupted = Required test interrupted
tl-review-results-confirmed = Review results confirmed
tl-ready-merge = Ready to merge
tl-item = Item { $as_str }: { $as_str2 }
tl-per-item-sign-off = Per-item sign-off reasons recorded
tl-task-stopped-worktree-kept = Task stopped; worktree kept
tl-last-run-didn-t = The last run didn't end normally
tl-phase-handed-over = Phase handed over to { $to }
tl-external-tracker-references-updated = External tracker references updated
tl-actual-model = Actual model
tl-claimed-steps = Claimed steps
tl-reported-progress = Reported progress
tl-asked-question = Asked a question
tl-proposed-map-change = Proposed a map change
tl-sent-report = Sent a report
tl-checkpoint-recorded = Checkpoint recorded
tl-merge-confirmed = Merge confirmed
tl-reverting-merge-confirmed = Reverting the merge confirmed
tl-merge-reverted = Merge reverted
tl-revert-refused = Revert refused
tl-revert-record-not-verified = Revert record not verified
tl-merged-into-target-branch = Merged into the target branch
tl-merged-check-afterwards-found = Merged; the check afterwards found a problem
tl-needs-attention = Needs attention
tl-external-map-updated = External map updated
tl-applied = Applied
tl-task-committed-not-merged = Task committed; not merged into the target branch yet
tl-waiting-merge = Waiting to merge
tl-merge-refused = Merge refused
tl-s = { $ms }.{ $ms2 } s
tl-min-s = { $minutes } min { $ms } s

## Service calls
calls-do-item-has-changed = This to-do item has changed; check it before going on.
calls-map-was-switched-refresh = The map was switched; refresh the activity.
calls-map-s-activity-list = The map's activity list is incomplete; read it again.
calls-map-being-made-for = Please wait for the current draft to finish or stop before starting another.
calls-repository-isn-t-in = That repository isn't in the repo group, or isn't on this computer
calls-added-from = added { $step } from { $repo }
calls-changed-how-used = changed how { $step } is used
calls-repository-isn-t-in-2 = That repository isn't in the repo group, or isn't on this computer.
calls-path-too-long-go = This path is too long; go back to the map and enter again.
calls-record-has-no-source = This record has no source location to open.
calls-only-items-business-plan = Only items of a business plan can have files added.
calls-dispatch-review-sheet-has = The dispatch review sheet has closed.
calls-role-can-t-be = That role can't be found.
calls-role-s-settings-can = That role's settings can't be found.
calls-phase-depends-on-isn = The phase it depends on isn't valid.
calls-enter-test-name = Enter the test name.
calls-review-sheet-changed-before = The review sheet changed before you confirmed; check it again.
calls-project-s-roles-are = The project's roles are saved.
calls-choose-codex-claude-or = Choose Codex, Claude or Gemini.
calls-step-no-longer-on = That step is no longer on the map.
calls-choose-task-first = Choose a task first.
calls-task-or-round-has = The task or round has changed; check it before going on.
calls-enter-review-reason = Enter the review reason.
calls-what-will-be-merged = What will be merged has changed; review it again.
calls-enter-message = Enter the message.
calls-confirm-external-map-s = Confirm the external map's update first.

## Chat (service)
hchat-looking-up-client-s = Looking up the client's model list…
hchat-model-list-connection-closed = The model list connection closed
hchat-model-list = { $provider } model list: { $e }
hchat-model-connection-closed = The model connection closed
hchat-plan-can-t-go =
    {""}
    {""}
    The plan can't go to dispatch: { $e }
hchat-file-must-be-inside = An @file must be inside the project.
hchat-file-can-t-be = The file can't be found, or can't be read.
hchat-project-folder-can-t = The project folder can't be read.
hchat-file-isn-t-in = The file isn't in the project.
hchat-no-permission-read = No permission to read it.
hchat-attachment-s-size-can = The attachment's size can't be read.
hchat-attachment-bytes-over-64 = The attachment is { $size } bytes, over the 64 KiB limit.
hchat-attachment-must-be-utf = An attachment must be UTF-8 text within 64 KiB.
hchat-conversation-already-running = A conversation is already running.
hchat-open-map = Open a map
hchat-enter-question-actual-model = Enter the question and the actual model ID.
hchat-unknown-agent = Unknown agent
hchat-version-plan-doesn-t = That version of the plan doesn't exist.
hchat-there-s-newer-version = There's a newer version of the plan; give feedback on that one.
hchat-there-s-newer-version-2 = There's a newer version of the plan; use that one.
hchat-version-has-no-business = This version has no business plan.
hchat-plan-has-no-such = The plan has no such item.
hchat-plan-s-record-has = The plan's record has changed; remove the old to-do item and add it again.
hchat-linked-existing-do-item = Linked to the existing to-do item · { $title }
hchat-already-in-do-list = "{ $title }" is already in the to-do list.
hchat-added-do-list = Added to the to-do list · { $step }
hchat-for-business-plan-add = For a business plan, add each item to the to-do list under Technical breakdown.
hchat-round-was-question-there = This round was a question; there's no plan to move to the to-do list.
hchat-plan-isn-t-tied = This plan isn't tied to any step. Add steps to the context and make it again.
hchat-plan-in-do-list = The plan is in the to-do list.
hchat-plan-in-do-list-2 = The plan is in the to-do list; the change orders you wrote were kept: { $join }
hchat-chosen-can-t-be = { $status }. The chosen { $model } can't be used now; choose another
hchat-claude-s-official-list = Claude's official list has { $usable_count ->
    [one] 1 model
   *[other] { $usable_count } models
} to choose from
hchat-these-can-t-confirm = . These can't confirm which model actually answered, so they aren't offered yet: { $join }
hchat-returned = { $provider } returned { $live_count ->
    [one] 1 model
   *[other] { $live_count } models
}
hchat-read = Read · { $display } · { $bytes }
hchat-read-2 = Read · { $display }

## Service views
view-workspace-clean = Workspace clean
view-text = { $dirty ->
    [one] 1 uncommitted change
   *[other] { $dirty } uncommitted changes
}
view-nothing-committed-yet = Nothing committed yet
view-not-on-branch = Not on a branch { $hint }
view-not-in-git = Not in Git
view-can-t-check-workspace = Can't check the workspace
view-checking-workspace = Checking the workspace…
view-text-2 = { $text } ({ $detail })
view-text-3 = { $a }, { $b }
view-more = { $a }, { $b } and { $titles_count } more
view-task = this task
view-text-4 = "{ $title }"
view-can-be-checked-once = It can be checked once every phase has passed review
view-interrupted = Interrupted
view-expired = Out of date
view-not-run-yet = Not run yet
view-no-command-set-yet = No command set yet
view-stopped-as-asked-didn = Stopped as asked, didn't finish
view-over-time-limit-stopped = Over the time limit, stopped
view-round-command-or-files = The round, the command or the files changed after it ran; run it again
view-merged-check-found-problem = Merged; the check found a problem
view-external-map-applied-code = External map applied; the code branch didn't change
view-merge-refused = Merge refused
view-task-committed-not-merged = Task committed; not merged into the target branch yet
view-workspace-integrity = Workspace integrity
view-role-scope = Role / scope
view-read-only-review = Read-only review
view-code-locations = Code locations
view-business-review = Business review
view-not-verified = Not verified
view-not-applicable = Not applicable
view-took = Took { $took }

## Activity work
aw-task-folder-missing = The task folder is missing
aw-task-doesn-t-belong = The task doesn't belong to this project's worktree.
aw-map-has-no-file = The map has no file name
aw-task-map-isn-t = The task map isn't in this project's own folder.
aw-task-s-git-worktree = The task's Git worktree or branch has changed.
aw-changed-files = Changed files
aw-places-reached = Places reached
aw-functions-not-confirmed = Functions not confirmed
aw-place-not-on-map = A place not on the map
aw-code-location-needs-checking = The code location needs checking
aw-task-has-passed-review = The task has passed review; this page is read-only.
aw-original-task-has-passed = The original task has passed review or been merged; this page is read-only.
aw-map-or-task-changed = The map or the task changed while it was being read; check again.
aw-map-changed-after-was = The map changed after it was shown; check again.
aw-question-doesn-t-match = The question doesn't match this check
aw-answer-was-written-into = The answer was written into the map history shown.
aw-proposal-doesn-t-match = The proposal doesn't match this check
aw-proposal-approved-its-differences = The proposal is approved and its differences recorded.
aw-proposal-rejected = The proposal is rejected.
aw-changed-functions-can-only = Changed functions can only be placed inside a task worktree
aw-function-no-longer-waiting = This function is no longer waiting to be placed; check again.
aw-task-s-content-changed = The task's content changed; check again.
aw-placed-in-task-map = Placed { $code } in the task map
aw-refresh-isn-t-write = Refresh isn't a write
aw-older-task-s-content = The older task's content or state changed; check again.
aw-check-current-content-first = Check the current content first
aw-checking-please-wait = Checking; please wait.
aw-window-has-closed = This window has closed.
aw-approved-proposal-can-t = That approved proposal can't be found; check again.
aw-checking-thread-has-ended = The checking thread has ended
aw-checking-current-state-failed = { $note } Checking the current state failed: { $e }
aw-map-change = Map change

## Task actions
ha-implementing = Implementing
ha-independent-review-running = Independent review running
ha-submitting-your-review = Submitting your review
ha-checking-review-results = Checking the review results
ha-starting-new-round = Starting a new round
ha-preparing-merge-review = Preparing the merge review
ha-merging = Merging
ha-preparing-revert-review = Preparing the revert review
ha-reverting-merge = Reverting the merge
ha-reading-test-results = Reading test results
ha-saving-test-command = Saving the test command
ha-running-required-tests = Running required tests
ha-handing-over-next-phase = Handing over to the next phase
ha-exporting-summary = Exporting the summary
ha-updating-external-tracker = Updating the external tracker
ha-wait-for-current-action = Wait for the current action to finish
ha-task-has-nothing-running = This task has nothing running.
ha-task-doing-another-step = This task is doing another step; try again once it's done.
ha-reference-material-over-64 = The reference material is over 64 KiB
ha-external-reference-json-isn = The external reference JSON isn't valid: { $e }
ha-test = { $name }: test { $known }
ha-stopped-as-asked = { $name } stopped as asked · { $e }
ha-step-was-interrupted-unexpectedly = This step was interrupted unexpectedly; please try again.
ha-copied-s-summary-references = Copied { $name }'s summary and references
ha-added = { $name }: { $count ->
    [one] 1 external tracker reference
   *[other] { $count } external tracker references
} added
ha-updated = { $name } updated
ha-reverted-s-merge = Reverted { $name }'s merge
ha-committed-but-not-merged = { $name } is committed but not merged into the target branch yet · { $reason }
ha-s-external-map-updated = { $name }'s external map is updated; { $if }. The original is backed up in the task folder
ha-code-merged-into-target = the code is merged into the target branch
ha-target-branch-didn-t = the target branch didn't change
ha-merged-into-target-branch = { $name } is merged into the target branch
ha-merged-into-target-branch-2 = { $name } is merged into the target branch · { $reason }

## Task view
tv-task-s-worktree-moved = The task's worktree moved; refresh the tasks before opening it.
tv-worktree-can-t-be = This worktree can't be opened in VS Code.
tv-worktree-path-can-t = { $id }: the worktree path can't be verified
tv-git-baseline-isn-t = { $id }: the Git baseline isn't valid
tv-external-map-applied = External map applied
tv-review-passed = Review passed
tv-delivered-waiting-for-review = Delivered, waiting for review
tv-run-didn-t-finish = A run didn't finish; needs checking
tv-assigned = Assigned
tv-committed-waiting-merge = Committed, waiting to merge
tv-review-confirmed-waiting-merge = Review confirmed, waiting to merge
tv-waiting-for-review-be = Waiting for review to be confirmed
tv-waiting-run = Waiting to run
tv-some-phases-delivered = Some phases delivered
tv-red-line-checking-thread = The red-line checking thread has ended
tv-phase-has-no-delivery = This phase has no delivery
tv-past-delivery-has-no = This past delivery has no record of the phase's changes
tv-changes-when-phase-delivered =
    The changes when this phase delivered
    { $body }
tv-every-change-since-dispatch =
    Every change since dispatch
    { $from_utf8_lossy }
tv-candidate-changes-external-map =
    {""}
    Candidate changes to the external map
    {""}
tv-worktree-changed-while-reading = The worktree changed while reading; look at the changes again.

## Task actions
ha-code-merged = the code is merged into the target branch
ha-target-unchanged = the target branch didn't change

## Chat (service)

## Assembly (service)
asm-new-project-s-map = The new project's map can't be read: { $e }
asm-new-project-s-map-2 = The new project's map isn't in the right format: { $e }
asm-map-has-be-in = The map has to be in a folder
asm-new-project-s-folder = The new project's folder can't be made: { $e }
asm-folder-already-has-map = This folder already has a map. To add modules to it, just open it.
asm-new-project = New project
asm-new-project-put-together = A new project put together from existing modules. Each step says which repository it came from and how it's used; once its code is in, it has landed.
asm-has-no-map-yet = { $source } has no map yet. Open it and draw one first.
asm-s-map-has-no = { $source }'s map has no { $step }
asm-there-s-no-assembly = There's no assembly change to undo or redo.
asm-map-couldn-t-be = The map couldn't be written back: { $e }
asm-step-other-steps-in = This step is { $iter }, and the other steps in the new project are { $iter2 }: different languages. Choose "Reference only", or connect them through an interface.
asm-new-project-s-map-3 = The new project's map isn't in a docs folder.
asm-repository-has-no-map = This repository has no map yet.
asm-code-reading-thread-ended = The code-reading thread ended unexpectedly
asm-assembly-order-thread-ended = The assembly-order thread ended unexpectedly
asm-new-project-s-map-4 = The new project's map has no steps added from other repositories yet.
asm-source-isn-t-in = Source { $name } isn't in the repo group; add it back first.
asm-has-no-map = { $name } has no map

## Project maps
pmaps-interface-modules-couldn-t = The interface modules couldn't be read from the project's settings; the agent will add them when it draws the map
pmaps-choose-repository-folder = Choose a repository folder
pmaps-repository-folder-has-no = The repository folder has no name
pmaps-repository-already-has-map = This repository already has a map; open it directly
pmaps-can-t-check-whether = Can't check whether the repository already has a map
pmaps-can-t-find-archmap = Can't find Coevon's data folder
pmaps-can-t-read-repository = Can't read the repository folder's name
pmaps-there-s-already-file = There's already a file there; choose another place
pmaps-map-in-repository = This map is in the repository. Drafting from the code is only for maps kept in the application's own folder; nothing is written into the repository.
pmaps-map-has-steps-now = This map has steps now, so it wasn't drawn over.
pmaps-choose-where-map-file = Choose where the map file goes
pmaps-can-t-find-map = Can't find the map's folder
pmaps-choose-place-in-archmap = Choose a place in Coevon's data folder, outside the repository
pmaps-can-t-find-project = Can't find the project preferences
pmaps-place-keeps-project-preferences = This place keeps the project preferences; choose another
pmaps-can-t-make-map = Can't make the map's folder
pmaps-can-t-make-map-2 = Can't make the map draft
pmaps-can-t-write-map = Can't write the map draft
pmaps-can-t-save-map = Can't save the map draft

## Repo group (service)
rgroup-repository-set-map-only = This repository is set to map only: its code isn't read, so it can't be seen here. Clear "Map only" in the repo group.
rgroup-system-stale = The group or a map changed while the system map was being built. Build it again.
rgroup-empty-member = Every repository in the group needs a name.
rgroup-changed = The repo group changed elsewhere. Reopen the window and try again.
rgroup-already-here = This repository is already here or busy.
rgroup-repo-group-couldn-t = The repo group couldn't be saved: { $e }
rgroup-repo-group-file-couldn = The repo group file couldn't be saved: { $e }
rgroup-repo-group-file-can = This repo group file can't be read: { $e }
rgroup-repository-isn-t-in = That repository isn't in the repo group
rgroup-repository-has-no-git = This repository has no Git address recorded; find it yourself and add the folder.
rgroup-folder-already-has-folder = That folder already has a folder of the same name; choose another place.
rgroup-doesn-t-look-like = That doesn't look like a Git address.
rgroup-choose-two-four-steps = Choose two to four steps to compare.
rgroup-repository-isn-t-in-2 = That repository isn't in the repo group.
rgroup-isn-t-on-computer = { $name } isn't on this computer; clone it first.
rgroup-has-no-map-yet = { $name } has no map yet.
rgroup-s-map-can-t = { $name }'s map can't be read.
rgroup-system-map-needs-at = A system map needs at least two repositories with maps. Add repositories to the group first; open any without a map and draw one.
rgroup-system-map-thread-ended = The system-map thread ended unexpectedly
rgroup-s-map-can-t-2 = { $name }'s map can't be read: { $e }
rgroup-s-map-isn-t = { $name }'s map isn't in the right format: { $e }
rgroup-system-map-couldn-t = The system map couldn't be saved: { $e }

## Usage
usage-min-s = { $minutes } min { $seconds } s
usage-s = { $seconds } s
usage-took = took { $time }
usage-text = { $actions ->
    [one] 1 action
   *[other] { $actions } actions
}
usage-text-2 = { $calls ->
    [one] 1 call
   *[other] { $calls } calls
}
usage-tokens-in-from-cache = { $token_count } tokens in ({ $token_count2 } from the cache)
usage-tokens-in = { $token_count } tokens in
usage-tokens-from-cache = { $token_count } tokens from the cache
usage-tokens-out = { $token_count } tokens out
usage-min = { $minutes } min
usage-h = { $hours } h
usage-h-min = { $hours } h { $minutes } min
usage-about-tokens = about { $about } tokens

## Source links
srcl-source-file-can-t = Source file { $file } can't be found
srcl-line-number-too-large = The line number is too large
srcl-line-number-outside-current = The line number is outside the current file.
srcl-setting-defined-in-several = The setting is defined in several places, so its source line can't be told.
srcl-setting-can-t-be = The setting can't be found in the current file.
srcl-file-outside-worktree = The file is outside the worktree
srcl-symbol-matches-in-current = Symbol { $symbol } matches { $rows_count ->
    [one] 1 place
   *[other] { $rows_count } places
} in the current file.
srcl-function-s-place-in = This function's place in the code can't be found.
srcl-code-changed-while-finding = The code changed while finding it; please try again.
srcl-vs-code-can-t = VS Code can't be found. Install VS Code and try again.
srcl-finding-current-source = Finding the current source…
srcl-source-finding-thread-has = The source-finding thread has closed
srcl-source-file-has-been = The source file has been removed
srcl-copied = Copied { $location }
srcl-opened = Opened { $location }

## Pre checks
hchecks-agent = This agent
hchecks-can-t-change-code = { $name } can't change code on this computer yet: its file isolation hasn't been verified, so the check will stop it. Use Codex to implement.
hchecks-claude-code-looks-only = Claude Code looks only at the delivery note, the changes and the test results sent to it, and doesn't open the code folder. This computer must be signed in to Claude and running the Claude safety proxy (Claude Proxy Guard).
hchecks-claude-code-looks-only-unix = Claude Code looks only at the delivery note, the changes and the test results sent to it, and doesn't open the code folder. This computer must be signed in to Claude.
hchecks-gemini-looks-only-at = Gemini looks only at the delivery note, the changes and the test results sent to it; it can't use any tool and doesn't open the code folder.
hchecks-checking-permissions-on-computer = Checking permissions on this computer.
hchecks-check-permissions-on-computer = Check the permissions on this computer first.
hchecks-treview-by-person = { $role }	review · by a person
hchecks-t-no-agent-set = { $role }	{ $part } · no agent set
hchecks-tsees-only-what-s = { $role }	sees only what's sent · { $actual } · only the delivery note, the chosen steps, this role's changes and the required test results are sent; it can't use tools
hchecks-tthis-kind-review-can = { $role }	this kind of review can't be used now: { $e }
hchecks-version-unknown = version unknown
hchecks-t-usable-t = { $role }	{ $part } · { $name } { $model } · usable	{ $version } · { $detail }
hchecks-t-blocked-t = { $role }	{ $part } · { $name } { $model } · blocked: { $detail }	{ $version }
hchecks-preview-thread-was-interrupted = The preview thread was interrupted
hchecks-pre-check-thread-has = The pre-check thread has closed.

## Session
hsession-older-project-preferences-couldn = The older project preferences couldn't be read: { $e }
hsession-project-preferences-couldn-t = The project preferences couldn't be read: { $e }
hsession-map-activity-waiting-for = The map activity waiting for review can't be read: { $e }
hsession-recent-projects-couldn-t = The recent projects couldn't be saved: { $e }
window-state-unsaved = This map has unsaved changes
window-state-conflict = Another window changed the same order or test command. The saved version is intact. Cancel to copy your edits first.
window-state-unavailable = The window settings for this map could not be saved. Check file access or cancel to copy your edits first.
window-state-discard = Discard unsaved changes
hsession-orders-changed = The selected to-do items changed. Check the updated list before continuing.
hsession-uncertain-target = The original code location for { $id } changed. Keep your notes, remove the old reference and select the target again.
hsession-preferences-conflict = Another window changed the same data. Copy any edits you want to keep. Reopen the current map to discard unsaved changes.
hsession-project-preferences-couldn-t-2 = The project preferences couldn't be saved: { $e }
hsession-task-can-t-be = This task can't be found; refresh the task list.
hsession-project-s-tasks-couldn = The project's tasks couldn't be read; refresh and try again
hsession-current-map-couldn-t = The current map couldn't be read
hsession-map-has-changed-open = The map has changed; open it again before fixing the map
hsession-map-do-item-couldn = The map to-do item couldn't be saved; please try again
hsession-what-you-selected-no = What you selected is no longer on the map; select again.
hsession-frozen-waiting-for-you = { $task_name } is frozen and waiting for you to start it.

## Workspace agents
hagents-what-agent-said-about = What the agent said about itself, not checked
hagents-submitted-map-proposal = Submitted a map proposal
hagents-reported-interface-evidence = Reported interface evidence
hagents-reported-test-results = Reported test results
hagents-earlier-record-not-checked = An earlier record, not checked now
hagents-round = Round { $round }

## Service: task_info
task-info-task-root-folder-can = The task root folder can't be found
task-info-older-task-isn-t = The older task isn't in the current project
task-info-task-reading-thread-has = The task-reading thread has ended.
task-info-frozen-prompt-settings = { $stage_name } · frozen prompt and settings
task-info-task-s-round-has = The task's round has changed; open it again.
task-info-phase-can-t-be = This phase can't be found; refresh the tasks.

## Service: dispatch/review
dispatch-review-file-isn-t-among = This file isn't among the files that can be picked.
dispatch-review-several-phases-picked-map = Several phases picked this map; take it out of the other phases, or dispatch them separately
dispatch-review-project-has-uncommitted-changes = The project has uncommitted changes. Commit or undo them first, then dispatch.
dispatch-review-choose-agent-implements = { $role }: choose the agent that implements.
dispatch-review-choose-how-s-reviewed = { $role }: choose how it's reviewed.
dispatch-review-enter-review-model-or = { $role }: enter the review model, or switch to manual review.
dispatch-review-review-implementation-use-same = { $role }: review and implementation use the same model, which isn't an independent review. Choose another review model, or switch to manual review.
dispatch-review-tick-at-least-one = { $name }: tick at least one file it may change.

## Service: next
next-round-has-already-passed = This round has already passed review
next-phase-has-already-delivered = This phase has already delivered
next-run-didn-t-end = A run didn't end normally; choose "Check unfinished runs" first
next-task-has-stopped-start = The task has stopped; start a new round to go on
next-finish-phase-depends-on = Finish the phase it depends on first
next-can-be-reviewed-once = It can be reviewed once every phase has delivered

## Service: map_updates
map-updates-map-update-agent-handed = The map update the agent handed in contains something the application can't read. Have the agent run the check and fix it until it passes, then hand it in.
map-updates-changed = The map or the proposed update has changed. Review it again.
map-updates-no-map-update-waiting = No map update is waiting for review
map-updates-after-accepting-map-check = After accepting, the map check fails: { $first }
map-updates-map-update-agent-handed-2 = The map update the agent handed in isn't complete JSON; there's an error near line { $line }. Have the agent fix it, then hand it in.
map-updates-what-agent-handed-in = What the agent handed in isn't a map: it has no list of stages. Have the agent copy the map as the order says, then change it.
map-updates-map-update-agent-handed-3 = The map update the agent handed in didn't pass the check ({ $found_count ->
    [one] 1 place
   *[other] { $found_count } places
}), for example: { $first }. Have the agent run the check and fix it until it passes, then hand it in.

## Service: dispatch/scope
dispatch-scope-file-scope-must-be = The file scope must be files relative to the repository, without parent paths.
dispatch-scope-parent-folder-missing = The parent folder is missing
dispatch-scope-new-file-s-parent = The new file's parent folder must exist and be verifiable
dispatch-scope-new-file-s-parent-2 = The new file's parent folder is outside the repository.
dispatch-scope-work-can-t-be = Work can't be dispatched to this folder.
dispatch-scope-file-name-missing = The file name is missing
dispatch-scope-code-scope-has-absolute = The code scope has an absolute or parent path.
dispatch-scope-code-location-outside-repository = The code location is outside the repository
dispatch-scope-code-location-can-t = Code location { $name } can't be dispatched

## Service: dispatch/freeze
dispatch-freeze-scope-map-covers-has = The scope the map covers has changed; review again.
dispatch-freeze-roles-have-changed-review = The roles have changed; review again.
dispatch-freeze-some-files-weren-t = Some files weren't shown to you on the review sheet; review again.
dispatch-freeze-required-tests-set-by = Required tests set by the map can't be removed. To change them, change the map first.
dispatch-freeze-do-items-roles-branch = The to-do items, roles, branch or map have changed; review again.
dispatch-freeze-review-sheet-doesn-t = The review sheet doesn't match the situation now; review again before dispatching.
dispatch-freeze-worktree-kept-at = { $e }. The worktree is kept at { $folder }

## Service: decisions
decisions-phase = this phase
decisions-question-waiting-for-your = A question is waiting for your answer
decisions-agent-asked-question-needs = An agent asked a question and needs more information from you.
decisions-map-differences-waiting-for = Map differences waiting for review
decisions-check-proposal-s-changes = Check the proposal's changes, then decide whether to approve.
decisions-version-plan-has-work = Version { $version } of the plan has work items in the to-do list, waiting for you to review and dispatch
decisions-version-plan-isn-t = Version { $version } of the plan isn't in the to-do list yet

## Service: drill/layers
drill-layers-step-no-longer-on = That step is no longer on the map. Go back to the map and look.
drill-layers-stage-no-longer-on = That stage is no longer on the map. Go back to the map and look.
drill-layers-interface-no-longer-on = That interface is no longer on the map. Go back to the map and look.
drill-layers-not-on-map = Not on the map
drill-layers-function-can-t-be = This function can't be found in the code any more; it may have been renamed or moved. Go back up a level and look.
drill-layers-level-isn-t-recognized = This level isn't recognized. Go back to the map and try again.

## Service: code_facts
code-facts-code-reading-component-installed = The code-reading component installed with Coevon can't be found. Reinstall, then try again.
code-facts-project-s-code-folder = Cannot read the project’s code folder. Check access to the selected folder and its Git repository.
code-facts-code-folder-has-index = The code folder has an index another tool left behind; delete it, then try again.
code-facts-reading-code-was-cancelled = Reading the code was cancelled.
code-facts-reading-code-timed-out = Reading the code timed out. That happens with very large projects; try again later.
code-facts-code-couldn-t-be = The code couldn't be read in full; try again later.

## Service: chat/proposals
chat-proposals-version-plan-doesn-t = That version of the plan doesn't exist
chat-proposals-there-s-newer-version = There's a newer version of the plan; review it again.
chat-proposals-business-plan-missing = The business plan is missing
chat-proposals-add-steps-context-make = Add steps to the context and make a new technical plan, then review and dispatch.
chat-proposals-question-doesn-t-lead = A question doesn't lead to dispatch.

## Service: map_watch
map-watch-outside-change-can-t = The outside change can't be read again, so the map read last time is still shown. { $e }
map-watch-outside-change-switched-map = An outside change switched the map's workspace; open the project again to confirm.
map-watch-loaded-map-changed-outside = Loaded the map changed outside.
map-watch-map-activity-waiting-for = {" "}The map activity waiting for review couldn't be refreshed for now.

## Service: project/legacy
project-legacy-older-map-difference = Older map difference { $d }
project-legacy-older-do-item = Older to-do item

## Service: extensions
extensions-no-such-extension = No such extension
extensions-extension-settings-couldn-t = The extension settings couldn't be saved: { $e }

## Service: task_view/compare
task-view-compare-step-comparison-was-interrupted = The step comparison was interrupted.
task-view-compare-steps-actually-changed-can = The steps actually changed can't be checked right now; refresh the task and try again.

## Service: roles
roles-project-has-no-role = The project has no role { $id }.
roles-roles-were-updated-from = The roles were updated from another window; cancel and open them again.

## Service: dispatch/roles
dispatch-roles-no-team-roles = No team roles
dispatch-roles-role-has-no-id = A role has no id

## Service: repo_status
repo-status-git-status-thread-has = The Git status thread has ended

## Service: main
main-unrecognized-request = Unrecognized request: { $e }

## Service: creating
creating-code-reading-thread-ended = The code-reading thread ended unexpectedly.

## Service: first_map
first-map-summary = Draft worked out from the code: { $stages ->
    [one] { $stages } stage
   *[other] { $stages } stages
}, { $steps ->
    [one] { $steps } step
   *[other] { $steps } steps
}; nobody has reviewed it yet.
first-map-summary-reviewed = Map worked out from the code: { $stages ->
    [one] { $stages } stage
   *[other] { $stages } stages
}, { $steps ->
    [one] { $steps } step
   *[other] { $steps } steps
}; reviewed.
first-map-version = Draft
first-map-stage-and-more = { $name } and more
first-map-title-in = { $title } ({ $place })
first-map-list-sep = ,{" "}
first-map-lane-main = Main program
first-map-lane-isr = Interrupts
first-map-lane-task = Tasks and threads
first-map-lane-timer = Timers
first-map-lane-frame = Frame loop
first-map-lane-host = Host extension points
first-map-context-entry = entry point
first-map-context-isr = interrupt
first-map-context-callback = interrupt callback
first-map-context-task = task or thread
first-map-context-timer = timer
first-map-context-frame = frame loop
first-map-context-host = host extension point
first-map-more-files = { $count } files including { $file }
first-map-more-files-detail = Explore these files from { $names }. Each file has one representative function. Their order does not imply a call chain.
first-map-step-where = In { $file }, line { $line }.{" "}
overview-choose-folder = Choose a folder to open its map
overview-folder-only = This step covers files in the current folder. Open a file from its code location.
overview-no-index = Folder overviews have no function index. Open a submap to explore functions and changes.
overview-summary = The source tree contains { $files } files in { $dirs } subdirectories. Links show Kbuild rules. Open a folder to explore it.
overview-summary-folders = The folder contains { $files } files in { $dirs } subdirectories. Open a folder to explore it.
overview-empty-folder = This folder has no files to put on a map.
overview-count = Files in this group · { $files }
overview-lane = Source tree
overview-root = Top-level files
overview-core = Boot and kernel core
overview-memory = Memory and libraries
overview-storage = File systems and I/O
overview-network = Networking
overview-devices = Drivers and audio
overview-arch = Architectures and virtualization
overview-security = Security and cryptography
overview-interfaces = Interfaces and samples
overview-tools = Build and development tools
overview-docs = Documentation and licenses
first-map-direct-call = Direct call
first-map-step-callers-none = Nothing was found that calls it
first-map-step-callers = Called from { $count ->
    [one] { $count } place
   *[other] { $count } places
}
first-map-step-callers-outside = Called from { $count ->
    [one] { $count } place
   *[other] { $count } places
}, including { $outside ->
    [one] { $outside } place
   *[other] { $outside } places
} in other stages
first-map-step-calls-none = ; it calls no other function in this project.{" "}
first-map-step-calls = ; it calls { $names }.{" "}
first-map-step-calls-more = ; it calls { $count ->
    [one] { $count } function
   *[other] { $count } functions
} in all, including { $names }.{" "}
first-map-step-scanned = The scan recognised it as: { $kinds }.
first-map-module-found = The scan found it in the code, used in { $count ->
    [one] { $count } place
   *[other] { $count } places
}; nobody has reviewed it yet.
first-map-nothing-to-draw = No function in the code could go on the map: it may all be tests, examples or a language that isn't supported.
first-map-malformed = The draft isn't in the right shape: { $problem }
first-map-unchecked = The draft didn't pass the map check: { $problems }
first-map-problems-sep = ;{" "}
first-map-none-passed = None of the code's functions passed the map check, so no draft could be made.
first-map-still-problems = The draft still had problems after three checks.

## Service: dispatch/prepare
dispatch-prepare-steps = steps
dispatch-prepare-files = files
dispatch-prepare-another-task = another task
dispatch-prepare-task-still-holds-finish = Task { $task } still holds { $join }. Finish or stop it first, or take out the overlap.
dispatch-prepare-and = {" "}and{" "}
dispatch-prepare-map-has-changed-open = The map has changed; open it again before reviewing.
dispatch-prepare-choose-at-least-one = Choose at least one to-do item.
dispatch-prepare-plan-s-record-has = The plan's record has changed; add it to the to-do list again.
dispatch-prepare-original-approval-record-missing = The original approval record is missing
dispatch-prepare-difference-has-no-approval = The difference has no approval
dispatch-prepare-plan-s-history-doesn = The plan's history doesn't exist
dispatch-prepare-refers-older-plan-review = { $step } refers to an older plan; review the latest version again.
dispatch-prepare-drawing-map-fixing-map = Drawing the map and fixing the map change different things; dispatch them separately
dispatch-prepare-source-root-outside-worktree = The source root is outside the worktree
dispatch-prepare-reviewed-business-plan-missing = The reviewed business plan is missing
dispatch-prepare-roles-goal-or-map = The roles, goal or map action have changed; review the business plan again.
dispatch-prepare-work-item-isn-t = This work item isn't allowed to change the map.
dispatch-prepare-can-t-be-found = { $id } can't be found in the map
dispatch-prepare-has-no-code-scope = { $step } has no code scope to freeze; bind a code location on the map first.
dispatch-prepare-couldn-t-be-confirmed = It couldn't be confirmed whether this would change the same place as another task: { $join }. Try again later.
dispatch-prepare-chosen-steps-or-files = The chosen steps or files are held by another task; wait for it to finish before dispatching

## Round limits
limits-reached-actions = Reached the limit you set: { $limit ->
    [one] 1 action
   *[other] { $limit } actions
}
limits-reached-minutes = Reached the limit you set: { $limit ->
    [one] 1 minute
   *[other] { $limit } minutes
}

## Runtime: run_host/redlines
redlines-checked-task-worktree-target = Checked the task worktree, the target branch and the original map
redlines-worktree-changed-during-read = The worktree changed during the read-only review
redlines-waiting-for-independent-review = Waiting for independent review
redlines-review-snapshot-doesn-t = The review snapshot doesn't match the current content
redlines-worktree-snapshots-before-after = The worktree snapshots before and after review match
redlines-waiting-for-business-verdict = Waiting for the business verdict
redlines-business-verdict-for-earlier = The business verdict is for an earlier snapshot
redlines-independent-review-passed = Independent review passed
redlines-independent-review-sent-back = Independent review sent it back
redlines-phase-has-no-frozen = This phase has no frozen required tests
redlines-checked-host-s-report = Checked the host's report and exit code
redlines-required-test-ended-with = A required test ended with a non-zero exit code
redlines-test-report-command-round = The test report, command, round or worktree snapshot changed
redlines-test-running = The test is running
redlines-test-was-interrupted-without = The test was interrupted, without a complete result
redlines-candidate-map-will-be = The candidate map will be checked at review
redlines-command-saved-waiting-run = Command saved, waiting to run
redlines-checked-host-test-report = Checked the host test report bound to the review
redlines-snapshot-or-test-report = The snapshot or test report bound to the review changed
redlines-existing-test-evidence-has = The existing test evidence has expired
redlines-host-test-evidence-missing = Host test evidence is missing
redlines-task-s-content-changed = The task's content changed while checking; refresh Tasks.
redlines-review-verdict-for-earlier = The review verdict is for an earlier snapshot
redlines-phase-didn-t-pass = A phase didn't pass
redlines-waiting-for-phases-review = Waiting for the phases' review verdicts
redlines-waiting-for-sign-off = Waiting for a manually entered sign-off reason
redlines-signed-off-with-reason = Signed off with a manually entered reason
redlines-item = Item { $key }: { $text }. { $detail }
redlines-checked-frozen-role-scope = Checked the frozen role scope and { $changes_count ->
    [one] 1 net change
   *[other] { $changes_count } net changes
}
redlines-outside-frozen-scope = Outside the frozen scope: { $into_iter }
redlines-problem-found-in-check = Problem found in the check after merging
redlines-checked-at-final-review = Checked at final review and merge
redlines-checked-at-final-review-2 = Checked at final review

## Runtime: run_host/mod
mod-frozen-phase-missing = The frozen phase is missing
mod-scope-drawing-or-fixing = The scope of drawing or fixing the map changed; review again
mod-acceptance-conditions-numbers-or = The acceptance conditions' numbers or content don't match; review again.
mod-task-root-folder-missing = The task root folder is missing
mod-task-worktree-s-record = The task worktree's record doesn't match the dispatch confirmation
mod-task-s-round-has = The task's round has changed; check it before going on.
mod-not-valid-task-folder = Not a valid task folder
mod-task-was-reverted = The task was reverted
mod-external-map-was-applied = The external map was applied and the task is over
mod-task-merged = The task is merged { $as_str }
mod-original-map-changed-after = The original map changed after confirming; review again: { $original }
mod-phase-isn-t-in = Phase { $id } isn't in the frozen plan
mod-task-has-passed-review = The task has passed review; what passed review can't be changed.
mod-task-worktree-changed-since = The task worktree changed since it was shown; check again.
mod-material-review-session = Material review session { $session_id }
mod-round-has-already-passed = This round has already passed review. Review what will be merged again; implementation needn't start again
mod-task-has-stopped-current = The task has stopped; the current worktree is kept
mod-worktree-changed-while-recording = The worktree changed while recording the phase's changes
mod-task-map-isn-t = The task map isn't valid: { $e }
mod-map-from-before-fix = The map from before the fix couldn't be read
mod-original-map-isn-t = The original map isn't valid
mod-candidate-map-isn-t = The candidate map isn't valid
mod-not-every-approved-map = Not every approved map difference was carried out: { $json }
mod-item-content-changed-review = Item { $key }: the content changed; review it again.
mod-frozen-phase-input-missing = The frozen phase input is missing
mod-content-differs-from-proof = The content differs from the proof the user reviewed
mod-worktree-changed-during-review = The worktree changed during review
mod-review-receipt-missing = The review receipt is missing

## Runtime: run_host/revert
revert-revert-form-changed-prepare = The revert form changed; prepare it again
revert-revert-content-in-temporary = The revert content in the temporary worktree can't be checked
revert-target-branch-couldn-t = The target branch couldn't fast-forward; check the checkout and prepare again
revert-revert-content-in-target = The revert content in the target checkout needs checking again
revert-revert-commit-has-landed = The revert commit has landed on the target branch; the revert still needs checking. { $reason }
revert-task-s-merge-record = The task's merge record can't be read
revert-task-s-commit-record = The task's commit record can't be checked
revert-merge-didn-t-land = This merge didn't land on the target branch, so it needn't be reverted
revert-task-has-no-merge = This task has no merge record yet
revert-merge-has-already-been = This merge has already been reverted
revert-checkable-merge-commit-missing = A checkable merge commit is missing
revert-merge-record-doesn-t = The merge record doesn't match the dispatch target
revert-external-map-s-merge = The external map's merge confirmation record can't be read
revert-map-check-record-applied = The map check record applied at the time is missing
revert-external-map-doesn-t = The external map doesn't match the merge confirmation record
revert-map-backup-from-before = The map backup from before the merge is missing
revert-target-branch-s-current = The target branch's current history doesn't have this merge commit
revert-earlier-revert-confirmation-can = The earlier revert confirmation can't be checked
revert-task-has-another-action = This task has another action going; prepare the revert later
revert-landed-revert-commit-s = The landed revert commit's message can't be read
revert-revert-commit-has-landed-2 = The revert commit has landed on the target branch; the files in the target checkout need checking again
revert-task-has-another-action-2 = This task has another action going; confirm the revert later
revert-revert-confirmation-couldn-t = The revert confirmation couldn't be written to the task log
revert-revert-has-landed-but = The revert has landed, but the result couldn't be written to the task log. Prepare it again and check
revert-reason-for-refusing-couldn = { $reason }. The reason for refusing couldn't be written to the task log

## Runtime: integration
integration-target-branch-or-head = The target branch or HEAD changed. Expected { $target } @ { $expected }, found { $branch } @ { $head }
integration-target-workspace-has = The target workspace has { $paths_count ->
    [one] 1 uncommitted path
   *[other] { $paths_count } uncommitted paths
}. { $names }
integration-path-outside-scope = Path outside the scope
integration-file-type-or-content = The file type or content can't be checked inside the worktree
integration-current-review-receipt-missing = The current review receipt is missing
integration-task-target-branch-or = The task, target branch or review round don't match
integration-review-receipt-has-expired = The review receipt has expired
integration-external-map-has-no = The external map has no frozen permission, or its original changed
integration-task-folder-missing = The task folder is missing
integration-another-merge-under-way = Another merge is under way
integration-review-sheet-changed-or = The review sheet changed, or the commit message is missing
integration-task-branch-changed = The task branch changed
integration-review-tick-confirm-external = Review and tick to confirm the external map's differences separately
integration-there-are-no-changes = There are no changes to merge
integration-external-map-s-review = The external map's review has expired
integration-task-branch-has-moved = The task branch has moved off the frozen baseline
integration-worktree-changed-before-committing = The worktree changed before committing
integration-files-changed-after-staging = Files changed after staging; review again
integration-commit-hook-changed-content = The commit content or history differs from what was reviewed. Review again before merging.
integration-committed-but-task-worktree = Committed, but the task worktree still has changes
integration-git-checkout-filter-would = A Git checkout filter would change { $file }'s reviewed content; review it again in the target checkout's form
integration-target-workspace-s-file = The target workspace's file content needs checking again. { $path }
integration-code-merged-external-map = The code is merged; the external map isn't updated yet. { $reason }

## Runtime: run_host/revert/checkout
revert-checkout-commit-history-can-t = The commit history can't be checked
revert-checkout-commit-history-in-repository = The commit history in the repository can't be checked
revert-checkout-current-checkout-isn-t = The current checkout isn't on this merge's target branch
revert-checkout-target-workspace-can-t = The target workspace can't be checked
revert-checkout-target-workspace-has = The target workspace has { $dirty_count ->
    [one] 1 uncommitted file
   *[other] { $dirty_count } uncommitted files
}
revert-checkout-target-branch-s-current = The target branch's current commit can't be checked
revert-checkout-files-revert-touches-can = The files the revert touches can't be read
revert-checkout-file-name-can-t = A file name can't be shown, so the revert can't be confirmed
revert-checkout-revert-s-temporary-folder = The revert's temporary folder can't be made
revert-checkout-temporary-worktree-s-path = The temporary worktree's path can't be read
revert-checkout-revert-s-temporary-worktree = The revert's temporary worktree can't be made
revert-checkout-merge-commit-doesn-t = The merge commit doesn't match the dispatch baseline
revert-checkout-external-map-s-merge = The external map's merge baseline can't be checked
revert-checkout-merge-commit-can-t = The merge commit can't be checked
revert-checkout-merge-s-range-can = The merge's range can't be checked
revert-checkout-merge-s-linear-commit = This merge's linear commit range can't be checked
revert-checkout-revert-commit-couldn-t = The revert commit couldn't be made; check the revert content and this computer's commit settings
revert-checkout-files-revert-touches-can-2 = The files the revert touches can't be checked
revert-checkout-revert-conflicts-with-later = The revert conflicts with later changes; check the conflicting files
revert-checkout-revert-commit-can-t = The revert commit can't be checked
revert-checkout-later-commits-conflicting-files = Later commits of the conflicting files can't be checked
revert-checkout-conflicting-files-commit-record = The conflicting files' commit record is incomplete

## Runtime: lib
lib-task-baseline-or-implementing = The task, baseline or implementing role is missing
lib-phase-or-role-settings = The phase or role settings are missing
lib-implementing-role-can-t = The implementing role can't independently review itself
lib-dispatch-scope-must-use = The dispatch scope must use file names relative to the repository
lib-phase-dependencies-have-cycle = The phase dependencies have a cycle or refer to an unknown phase
lib-unknown-phase = Unknown phase
lib-task-isn-t-ready = The task isn't ready, or the worktree already has a writer
lib-dependency-hasn-t-delivered = A dependency hasn't delivered yet
lib-no-matching-active-phase = No matching active phase or delivery evidence
lib-what-was-actually-written = What was actually written goes outside this phase's scope
lib-stop-current-writer-first = Stop the current writer first
lib-all-implementation-handovers-must = All implementation and handovers must be done first
lib-review-identity-read-only = The review identity, read-only snapshot or evidence doesn't match
lib-reviews-aren-t-all = The reviews aren't all in
lib-net-changes-go-outside = The net changes go outside the scope
lib-review-didn-t-pass = The review didn't pass, has expired, or is missing required tests

## Runtime: run_host/map_work
map-work-there-s-already-map = There's already a map-drawing job
map-work-there-s-already-map-2 = There's already a map-fixing job
map-work-draw-architecture-map = Draw the architecture map
map-work-update-map-match-code = Update the map: { $steps_count ->
    [one] 1 step doesn't
   *[other] { $steps_count } steps don't
} match the code
map-work-delivery-includes-steps-outside = The delivery includes steps outside this fix's scope
map-work-map-has-no-stages = The map has no stages
map-work-step-has-no-id = A step has no id
map-work-fixing-map-must-keep = Fixing the map must keep the step ids; a deleted step needs to say where it went
map-work-step-change-no-longer = A step to change is no longer on the candidate map
map-work-map-s-retirement-record = The map's retirement record isn't valid
map-work-deleted-step-must-move = A deleted step must move to the retirement record and say where it went
map-work-map-fix-goes-beyond = The map fix goes beyond the listed steps

## Runtime: run_host/worktask
worktask-not-valid-checkpoint-number = Not a valid checkpoint number
worktask-task-round-has-no = This task round has no such checkpoint
worktask-checkpoint-file-missing = The checkpoint file is missing
worktask-checkpoint-file-changed = The checkpoint file changed
worktask-worktree-changed-while-taking = The worktree changed while taking the checkpoint
worktask-not-valid-checkpoint-file = Not a valid checkpoint file
worktask-checkpoint-numbers-are-used = Checkpoint numbers are used up
worktask-unknown-watch-state = Unknown watch state
worktask-read-path-outside-task = The read path is outside the task worktree
worktask-worktree-changed-while-watching = The worktree changed while watching
worktask-worktree-changed-while-checking = The worktree changed while checking the review

## Runtime: run_host/handoff
handoff-hand-over-needs-new = A hand-over needs a new model and a hand-over note
handoff-only-stopped-task-or = Only a stopped task, or one whose phase was sent back, can be handed over
handoff-unknown-implementation-phase = Unknown implementation phase
handoff-model-effort-haven-t = The model and effort haven't changed; use continue instead
handoff-hand-over-runner-same = The hand-over runner is the same as the frozen independent review model
handoff-no-delivery-yet = No delivery yet
handoff-frozen-task-missing = The frozen task is missing
handoff-hand-over-file-name = The hand-over file name isn't valid
handoff-hand-over-settings-path = The hand-over settings path isn't valid
handoff-hand-over-settings-don = The hand-over settings don't match the frozen receipt

## Runtime: acceptance
acceptance-review-verdict-includes-items = The review verdict includes items outside this phase's scope.
acceptance-item-verdict-given-twice = Item { $key }: the verdict is given twice.
acceptance-item-enter-review-reason = Item { $key }: enter the review reason.
acceptance-item-review-verdict-missing = Item { $key }: the review verdict is missing.
acceptance-each-acceptance-condition-can = Each acceptance condition can have only one sign-off reason.
acceptance-phase-judged-not-passed = A phase judged it as failed.
acceptance-phase-still-has-no = A phase still has no review verdict.
acceptance-every-phase-judged-not = Every phase judged it not relevant or couldn't verify it; enter a sign-off reason.
acceptance-passed-no-sign-off = It passed; no sign-off reason is needed.
acceptance-signed-off-reason-recorded = Signed off; the reason is recorded.
acceptance-item = Item { $key }: { $problem }
acceptance-sign-off-reasons-include = The sign-off reasons include items outside this task.

## Runtime: run_host/external
external-external-map-mark-doesn = This external map mark doesn't belong to the current project
external-external-map-over-material = The external map is over this material's limit; split it, or edit the task's copy manually
external-external-map-delivery-over = The external map delivery is over the size limit
external-external-map-delivery-s = The external map delivery's JSON isn't valid. { $e }
external-external-map-delivery-s-2 = The external map delivery's note is missing
external-external-map-delivery-missing = The external map delivery is missing the agreed patch object
external-external-map-patch-can = The external map patch can't change the workspace or the format version
external-external-map-copy-changed = The external map copy changed

## Runtime: run_host/exchange
exchange-external-system-s-name = The external system's name isn't valid
exchange-enter-external-task-number = Enter the external task number or web link
exchange-external-link-isn-t = The external link isn't in the right format
exchange-external-link-must-be = The external link must be a task page address without credentials or query parameters
exchange-external-number-has-characters = The external number has characters that aren't valid
exchange-external-reference-isn-t = The external reference isn't bound to a task of this project, or there are too many
exchange-each-task-keeps-at = Each task keeps at most 64 external references

## Runtime: limits
limits-enter-whole-number-from = Enter a whole number from 1 to 4294967295 for the limit; leave it empty for no limit.
limits-enter-whole-number-above = Enter a whole number above zero for the limit; leave it empty for no limit.

## Runtime: run_host/diff
diff-not-valid-phase-file = Not a valid phase file
diff-not-valid-phase-changes = Not a valid phase changes file
diff-phase-s-changes-don = The phase's changes don't match the host's receipt

## Runtime: run_host/review/required
review-required-map-check-run-by = The map check is run by the host; no command needs setting
review-required-result-required-test-has = The result of required test { $name } has expired: the worktree changed after it ran. Run the test again, then start the review.
review-required-required-test-has-no = Required test { $name } has no usable result yet. Run the test first, then start the review.

## Runtime: run_host/review
review-phase-s-changes-for = This phase's changes for the material review are over 96 KiB; split the phase, or choose a review that can look at the worktree itself
review-external-map-s-differences = The external map's differences are over the material limit; review manually or split the phase
review-give-valid-verdict-reason = Give a valid verdict and reason for every acceptance condition of this phase.

## Runtime: run_host/integrate
integrate-writing-task-log-failed = { $err }; writing the task log failed: { $store }
integrate-git-operation-done-but = { $reason }; the Git operation is done, but writing the task log failed: { $error }
integrate-external-map-updated-backup = The external map is updated, backup { $backup }; writing the log failed: { $error }

## Runtime: integration/proof
integration-proof-file-path-isn-t = The file path isn't UTF-8

## Map check
check-needs-list-text = { $k } needs a list of text
check-needs-non-empty-text = { $k } needs non-empty text
check-outside-source-root = { $id }: outside the source root { $file }
check-file-not-found = { $id }: file not found { $file }
check-can-t-be-found = { $id }: { $join } can't be found in { $file } ({ $anchor })
check-criteria-accepts-only-io = criteria accepts only io, invariants, budget, red_lines
check-needs-file-symbol = needs file:symbol · { $r }
check-function-both-belongs-flow = A function both belongs to the flow and is marked outside it: { $r }
check-decision-needs-valid-step = A decision needs a valid step id
check-map-has-no-steps = The map has no steps yet
check-role-agent-can-only = Role { $id }: agent can only be codex, claude or gemini
check-role-hand-over-document = Role { $id }: hand-over document { $brief } doesn't exist
check-project-project-name-missing = project (the project name) is missing
check-code-root-doesn-t = The code root doesn't exist: { $root }
check-module-id-can-use = Module id '{ $id }' can use only lowercase letters, digits and hyphens
check-module-id-used-twice = Module id { $id } is used twice
check-module-has-no-name = Module { $id } has no name
check-stage-id-must-be = Stage id '{ $sid }' must be one or two capital letters
check-stage-id-used-twice = Stage id { $sid } is used twice
check-stage-has-no-name = Stage { $sid } has no name
check-stage-s-isn-t = Stage { $sid }'s { $k } { $shown } isn't in { $group }
check-step-id-must-start = Step id '{ $id }' must start with its stage's letter { $sid }, followed by a number
check-step-id-used-twice = Step id { $id } is used twice
check-step-id-retired-can = Step id { $id } is retired and can't be used again
check-has-no = { $id } has no { $k }
check-has-no-code-location = { $id } has no code location (code)
check-module-which-refers-isn = Module { $mid }, which { $id } refers to, isn't in modules
check-in-isn-t-stage = The { $end } '{ $id }' in { $k } isn't a stage, step or module id
check-module-s-via-isn = Module { $id }'s via '{ $v }' isn't a module id
check-history-entry-needs-object = A history entry needs an object and a list of ids
check-in-change-record-isn = { $id }, in the change record { $txt }, isn't on the map
check-module = Module { $id }
check-settings-source-outside-source = settings_source is outside the source root: { $file }
check-file-in-settings-source = A file in settings_source doesn't exist: { $file }
check-setting-can-t-be = { $id }: setting { $k } can't be found in { $files }
check-incomplete = Map check incomplete
check-source-changed = Files changed during the check. Save your work and try again.
check-structure-check-passed-older =
    The structure check passed. Older code locations get a compatibility check; run “anchors status” to see unverified anchors.
    {""}
check-map-code-don-t =
    The map and the code don't match:
    {""}

## Map updates (service)
update-text = { $label }: { $shown }
update-cleared = { $label }: (cleared)
update-name = Name
update-where = Where
update-handoff = Handoff
update-handoff-note = Handoff note
update-tag = Tag
update-what-does-now = What it does now
update-subheading = Subheading
update-what-does = What it does
update-group = Group
update-project-name = Project name
update-one-line-summary = One-line summary
update-text-2 = { $text } { $text2 }: { $steps ->
    [one] 1 step
   *[other] { $steps } steps
}{ $as_bool }
update-main-path = {" "}(main path)
update-text-3 = { $count ->
    [one] 1 link
   *[other] { $count } links
}, { $count2 ->
    [one] 1 loop
   *[other] { $count2 } loops
}, { $count3 ->
    [one] 1 exit
   *[other] { $count3 } exits
}; { $modules ->
    [one] 1 interface
   *[other] { $modules } interfaces
}
update-new-stage = New stage { $text } "{ $text2 }"
update-stage-renumbered-as = Stage { $text } "{ $text2 }" renumbered as { $text3 }
update-order-steps-in-stage = The order of the steps in stage { $text } "{ $text2 }" changed
update-stage-changed = Stage { $text } "{ $text2 }": { $k } changed
update-stage-removed = Stage { $text } "{ $text2 }" removed
update-new-step-in-stage = New step "{ $text }" in stage { $sid }, code { $key }
update-step-moved-from-stage = Step "{ $text }" moved from stage { $was_sid } "{ $stage_name }" to stage { $sid } "{ $stage_name2 }"
update-step-code-locations-changed = Step "{ $text }": code locations changed
update-step-interfaces-used-changed = Step "{ $text }": interfaces used changed
update-step-removed-was-in = Step "{ $text }" removed (was in stage { $sid })
update-new-interface = New interface "{ $text }"
update-interface-how-s-recognized = Interface "{ $text }": how it's recognized or what it goes via changed
update-interface-removed = Interface "{ $text }" removed
update-links = Links
update-loops = Loops
update-exits = Exits
update-lanes = Lanes
update-systems = Systems
update-start = Start
update-changed = { $label } changed
update-text-4 = { $more ->
    [one] 1 more
   *[other] { $more } more
}
update-how-stages-steps-are = How the stages and steps are arranged
update-map-s-name-summary = The map's name and summary
update-stage-name-description = Stage { $text } "{ $text2 }": name and description
update-step-name-description = Step { $text } "{ $text2 }": name and description
update-interface-name-description = Interface "{ $text }": name and description
update-map-update-isn-t = The map update isn't a map
update-stage-no-longer-on = That stage is no longer on the map
update-stage-no-longer-in = That stage is no longer in the map update
update-step-no-longer-in = That step is no longer in the map update
update-step-no-longer-on = That step is no longer on the map
update-interface-no-longer-in = That interface is no longer in the map update
update-interface-no-longer-on = That interface is no longer on the map
update-map-update-entry-isn = This map update entry isn't recognized

## Library: proposal
proposal-each-difference-needs-object = Each difference needs an object
proposal-difference-key-has-spaces = A difference key has spaces at the start or end
proposal-map-change-has-operation = Map change { $key } has an operation or content that isn't recognized
proposal-id-has-spaces-at = An id has spaces at the start or end
proposal-in-use-or-retired = { $id } is in use or retired
proposal-isn-t-valid-stage = { $id } isn't a valid stage or step id
proposal-new-step-needs-code = A new step needs a code location
proposal-not-valid-module-id = Not a valid module id
proposal-code-location-must-be = The code location must be inside the source root
proposal-step-can-t-be = Step { $id } can't be retired
proposal-handoff-refers-stage-doesn = handoff refers to a stage that doesn't exist
proposal-remove-needs-true-or = remove needs true or false
proposal-unknown-kind-flow = Unknown kind of flow
proposal-several-differences-change-same = Several differences change the same flow { $slot }
proposal-difference-refers-doesn-t = The difference it refers to doesn't exist
proposal-retirement-destination-doesn-t = The retirement destination doesn't exist or is retired
proposal-interface-module-refers-doesn = The interface module it refers to doesn't exist
proposal-flow-refers-something-doesn = The flow refers to something that doesn't exist or is retired
proposal-flow-remove-doesn-t = The flow to remove doesn't exist
proposal-proposal-key-missing = The proposal key is missing
proposal-workspace-path-must-be = The workspace path must be UTF-8
proposal-needs-approve-or-reject = Needs approve or reject
proposal-map-changed-after-review = The map changed after review; check again
proposal-proposal-s-version-changed = The proposal's version changed, or it was already handled
proposal-proposal-doesn-t-belong = The proposal doesn't belong to the project and workspace reviewed

## Library: module_edit
module-edit-file-not-found = File { $file } not found
module-edit-outside-source-folder = Outside the source folder
module-edit-enter-full-symbol-name = Enter the full symbol name: { $raw }
module-edit-outside-worktree = Outside the worktree
module-edit-repo-only-for-checking = --repo is only for checking and looking. To add a module, choose the map to write with --map.
module-edit-module-added = Module { $trim } added
module-edit-module-id-must-start = A module ID must start with a lowercase letter or digit, and contain only lowercase letters, digits and hyphens.
module-edit-map-already-has-id = The map already has ID { $id }; choose another module ID.
module-edit-module-id-retired-use = Module ID { $id } is retired; use a new ID.
module-edit-related-step-can-t = Related step { $step } can't be found; refresh the map and choose again.
module-edit-modules-needs-list = modules needs a list
module-edit-stages-missing = stages is missing
module-edit-nodes-missing = nodes is missing
module-edit-step-not-found = Step not found
module-edit-code-needs-non-empty = code needs non-empty text
module-edit-file-not-found-2 = File { $f } not found
module-edit-choose-function = Choose a function
module-edit-outside-source-root = Outside the source root
module-edit-function-already-on-map = The function is already on the map
module-edit-code-reference-missing = The code reference is missing
module-edit-function-can-t-be = Function: { $join } can't be found in { $file } ({ $projection })
module-edit-anchors-needs-list = anchors needs a list
module-edit-new-style-symbol-anchor = A new-style symbol anchor needs the source checked
module-edit-code-needs-list = code needs a list
module-edit-excluded-functions-needs-list = excluded_functions needs a list

## Library: worktree/external
worktree-external-map-was-changed-again = The map was changed again after the merge
worktree-external-map-backup-from-before = The map backup from before the merge can't be checked
worktree-external-map-backup-from-before-2 = The map backup from before the merge can't be read
worktree-external-original-map-s-binding = The original map's binding can't be checked
worktree-external-map-backup-from-before-3 = The map backup from before the merge doesn't match the dispatch record
worktree-external-external-map-can-t = The external map can't be locked
worktree-external-map-from-before-revert = The map from before the revert can't be saved aside
worktree-external-restoring-map-backup-can = Restoring the map backup can't be prepared
worktree-external-map-backup-can-t = The map backup can't be restored
worktree-external-restored-map-can-t = The restored map can't be checked
worktree-external-restored-map-s-content = The restored map's content needs checking again
worktree-external-map-folder-missing = The map folder is missing
worktree-external-external-map-changed-during = The external map changed during the comparison
worktree-external-map-difference-output-missing = The map difference output is missing
worktree-external-external-map-comparison-failed = The external map comparison failed, or its content changed
worktree-external-map-name-missing = The map name is missing
worktree-external-external-map-s-binding = The external map's binding changed
worktree-external-external-map-s-review = The external map's review sheet has expired; review again
worktree-external-external-map-s-content = The external map's content doesn't match the confirmation
worktree-external-original-map-changed-before = The original map changed before saving

## Library: board
board-archmap-task-root-must = ARCHMAP_TASK_ROOT must be an absolute path
board-task-folder-can-t = The task folder can't be used
board-task-folder-must-be = The task folder must be outside the original workspace
board-dispatch-lock-path-out = The dispatch lock path is out of bounds
board-another-dispatch-review-being = Another dispatch review is being confirmed; try again: { $e }
board-waiting-for-phase-start = Waiting for the phase to start
board-run-state-recorded-current = Run state recorded; the current process hasn't verified it
board-self-reported-activity-current = Self-reported activity; the current process hasn't verified it
board-task-map-missing = The task map is missing
board-task-workspace-missing = The task workspace is missing
board-task-folder-can-t-2 = The task folder can't be read: { $e }
board-task-folder-can-t-3 = The task folder can't be reached: { $e }
board-task-entry-can-t = A task entry can't be read: { $e }
board-text = { $id }: { $e }
board-task-folder-s-link = The task folder's link is out of bounds
board-task-metadata-out-bounds = The task metadata is out of bounds
board-task-map-isn-t = The task map isn't in the recorded worktree
board-task-round-file-out = The task round file is out of bounds

## Library: context
context-bytes = { $label } { $bytes } bytes
context-what-would-be-sent = What would be sent is { $total } bytes, over the { $LIMIT }-byte limit ({ $breakdown }). Choose fewer steps or files and try again.
context-attachment-looks-like-holds = The attachment "{ $join }" looks like it holds a secret; confirm before sending.
context-text = ", "
context-untitled = Untitled
context-selected-map-steps-are = The selected map steps are no longer valid
context-text-2 = { $direction } of { $from } · { $id } { $title }
context-attachment = { $label } (attachment { $index })
context-attachment-can-t-be = The attachment "{ $label }" can't be read: { $error }

## Library: map_edit
map-edit-path-can-t-be = The path can't be written as UTF-8
map-edit-user-data-folder-can = The user data folder can't be found
map-edit-workspace-mismatch-task-bound = WORKSPACE_MISMATCH: the task is bound only to its own worktree
map-edit-workspace-mismatch-edit-commands = WORKSPACE_MISMATCH: edit commands are bound only to the current task map
map-edit-workspace-mismatch-only-task = WORKSPACE_MISMATCH: only the task map can be written
map-edit-needs-non-empty-text = { $label } needs non-empty text
map-edit-needs-list-text = { $label } needs a list of text
map-edit-map-needs-object = The map needs an object
map-edit-history-needs-list = history needs a list
map-edit-question-already-has-another = The question already has another answer
map-edit-map-was-switched-or = The map was switched or changed; open it again
map-edit-map-path-has-no = The map path has no parent folder
map-edit-map-changed-while-editing = The map changed while editing

## Library: proposal/approval
proposal-approval-task-map-missing = The task map is missing
proposal-approval-task-worktree-missing = The task worktree is missing
proposal-approval-approval-record-from-current = The approval record from the current workspace can't be found
proposal-approval-proposal-has-newer-version = The proposal has a newer version or was withdrawn; review it again
proposal-approval-do-difference-doesn-t = The to-do difference doesn't match the original approved item
proposal-approval-do-target-doesn-t = The to-do target doesn't match the approved scope
proposal-approval-map-has-no-stages = The map has no stages
proposal-approval-object-or-its-stage = The object or its stage doesn't match
proposal-approval-differs-from-what-was = { $field } differs from what was approved
proposal-approval-approved-relation-missing = The approved { $field } relation { $text } is missing
proposal-approval-step-still-in-use = The step is still in use, or the retirement destination doesn't match
proposal-approval-stage-handoff-doesn-t = The stage handoff doesn't match
proposal-approval-flow-differs-from-what = The flow differs from what was approved
proposal-approval-unknown-approval-operation = Unknown approval operation
proposal-approval-checked = Checked

## Library: anchors
anchors-source-check-didn-t = The source check didn't find the file
anchors-settings-format-has-no = The settings format has no adapter
anchors-setting-repeated-or-doesn = The setting is repeated or doesn't exist
anchors-checked-file-location-or = Checked the file location or settings key
anchors-not-enough-coverage-confirm = Not enough coverage to confirm the definition
anchors-several-definitions-match = Several definitions match
anchors-candidate-has-no-separate = The candidate has no separate evidence of moving or renaming
anchors-original-signature-gone-overload = The original signature is gone; the overload's identity needs confirming
anchors-language-or-fingerprint-version = The language or fingerprint version doesn't match
anchors-fingerprint-baseline-used-missing = The fingerprint the baseline used is missing
anchors-only-definition-was-found = Only the definition was found; the implementation isn't confirmed to match
anchors-checked-against-definition-available = Checked against the definition and the available fingerprints
anchors-older-code-location-not = { $c } · an older code location, not migrated yet
anchors-anchors-must-be-array = anchors must be an array
anchors-repeated-anchor-or-code = A repeated anchor, or code conflicts with the anchors' projection

## Library: evidence
evidence-workspace-file-can-t = The workspace file can't be found
evidence-needs-non-empty-text = { $key } needs non-empty text
evidence-junit-xml-isn-t = The JUnit XML isn't well formed: { $e }
evidence-needs-junit-testsuite-testsuites = Needs a JUnit testsuite/testsuites
evidence-testcase-name-needs-non = testcase.name needs non-empty text
evidence-evidence-file-doesn-t = The evidence file doesn't exist
evidence-interface-module-doesn-t = The interface module doesn't exist
evidence-not-valid-kind-evidence = Not a valid kind of evidence
evidence-source-changed-while-reading = The source changed while reading the evidence
evidence-map-changed-check-module = The map changed; check the module again.
evidence-question-isn-t-in = The question isn't in this workspace
evidence-decision-record-can-t = The decision record can't be found

## Library: worktree
worktree-dispatch-needs-clean-git = Dispatch needs a clean Git workspace; commit or stash first.
worktree-git-operation-in-progress = A Git operation is still in progress ({ $state }). Check git status before continuing.
worktree-needs-root-folder-git = Needs the root folder of a Git workspace
worktree-external-name-collision = A changed repository file named @external-map conflicts with the external map. Keep that file unchanged in this task.
worktree-map-isn-t-committed = The map isn't committed
worktree-task-folder-must-be = The task folder must be outside the workspace
worktree-git-path-too-long = Git for Windows cannot open the worktree at this path. Choose a shorter folder for task data.
worktree-map-path-has-no = The map path has no file name
worktree-original-branch-changed-during = The original branch changed during dispatch; the worktree is kept at { $folder }
worktree-git-snapshot-failed = The Git snapshot failed: { $from_utf8_lossy }
worktree-task-folder-path-isn = The task folder path isn't UTF-8
worktree-not-valid-git-object = Not a valid Git object id

## Library: preview
preview-proposal-s-target-stage = The proposal's target stage doesn't exist
preview-nodes-needs-list = nodes needs a list
preview-flow-needs-list = The flow needs a list
preview-unknown-proposal-operation = Unknown proposal operation
preview-task-map-path-missing = The task map path is missing
preview-approved-proposal-version-can = The approved proposal version can't be found
preview-file-has-no-function = This file has no function definition that can be verified
preview-static-call-graph-covers = The static call graph covers only so much; runtime dispatch and outside definitions may be missing
preview-preview-includes-unknown-id = The preview includes an unknown id

## Library: repo_group/git
repo-group-git-already-exists-choose-another = { $into } already exists; choose another folder.
repo-group-git-branch-name-isn-t = The branch name isn't right.
repo-group-git-git-can-t-be = Git can't be found: { $e }
repo-group-git-cloning-didn-t-succeed = Cloning didn't succeed: { $from_utf8_lossy }
repo-group-git-checking-for-updates-didn = Checking for updates didn't succeed: { $from_utf8_lossy }
repo-group-git-git-s-answer-can = Git's answer can't be read: { $counts }
repo-group-git-you-have-uncommitted-changes = You have uncommitted changes; commit them before pulling.
repo-group-git-branch-has-no-remote = This branch has no remote branch, so there's nowhere to pull from.
repo-group-git-both-sides-have-new = Both sides have new commits; merge them in Git. They aren't merged automatically.

## Library: board/native
board-native-task-record-out-bounds = The task record is out of bounds
board-native-original-map-path-missing = The original map path is missing
board-native-worktree-path-missing = The worktree path is missing
board-native-task-worktree-or-map = The task worktree or map is out of bounds
board-native-not-valid-task-number = Not a valid task number
board-native-dispatch-number-or-role = The dispatch number or role record isn't valid

## Library: overlay
overlay-outside-agent = Outside agent
overlay-works-in-workspace-as = Works in this workspace (as the agent says)
overlay-active-in-workspace = Active in this workspace
overlay-has-open-question-waiting = Has an open question, waiting for confirmation

## Library: repo_group/system
repo-group-system-maybe = Maybe: { $kind } { $key }
repo-group-system-system-map = System map
repo-group-system-system-map-links-between = System map of { $parts_count ->
    [one] 1 repository
   *[other] { $parts_count } repositories
}: { $join }. The links between repositories are worked out from the code; the ones marked "Maybe" aren't certain.

## Library: agents/catalog
agents-catalog-model-list-too-large = The model list is too large
agents-catalog-looking-up-model-list = Looking up the model list failed { $status }
agents-catalog-claude-didn-t-answer = Claude didn't answer the model control request
agents-catalog-model-list-isn-t = The model list isn't in the right format
agents-catalog-client-returned-no-models = The client returned no models to choose from

## Library: app_state
app-state-older-version-s-data = The older version's data folder must be an absolute path
app-state-older-version-s-local = The older version's local data folder can't be found
app-state-older-project-preferences-need = The older project preferences need a JSON object
app-state-older-recent-projects-list = The older recent-projects list isn't valid

## Library: lib
lib-workspace-mismatch-source-folder = WORKSPACE_MISMATCH: the source folder is outside the bound worktree

## Library: agents/mod
agents-confinement-not-contained = Codex's sandbox didn't pass the check on this computer, so nothing was started ({ $mode }: { $seen }). Update Codex and try again. On Linux, also make sure the system lets Codex use its bubblewrap sandbox.
agents-confinement-not-stopped = Coevon couldn't confirm on this computer that Stop also ends programs left in the background, so nothing was started. Update Codex and try again.
agents-mod-role-uses-read-only = This role uses read-only access to the worktree
agents-mod-external-task-map-must = An external task map must be the host's copy in a task folder of its own

## Library: change_diff/batch
change-diff-batch-git-path-incomplete = The Git path is incomplete
change-diff-batch-new-path-rename-missing = The new path of the rename is missing

## Library: anchors/confirm
anchors-confirm-chosen-anchor-couldn-t = The chosen anchor couldn't be verified

## Library: anchors/bind
anchors-bind-enter-full-symbol-name = Enter the full symbol name

## Library: redact
redact-credentials-hidden = [credentials hidden]

## Library: repo_group/file
repo-group-file-repository = Repository

## Library: repo_group/compare
repo-group-compare-step-no-longer-on = This step is no longer on the map.

## Library: change_diff
change-diff-parsing-was-cancelled = Parsing was cancelled

## Library: assembly/take
assembly-take-isn-t-on-map = { $id } isn't on the map

## Library: assembly/plan
assembly-plan-new-project-s-map = The new project's map isn't in the right format
assembly-plan-there-s-no-such = There's no such stage
assembly-plan-only-ways-use-are = The only ways to use it are as is, reworked and reference only
assembly-plan-new-project-s-map-2 = The new project's map has no { $step }
assembly-plan-wasn-t-added-from = { $step } wasn't added from another repository

# Team collaboration
menu-team = Team collaboration
nav-team = Team
nav-team-tip = Configure team and view runs
collab-config = Team setup
collab-runs = Runs
collab-template = Template
collab-template-plan = Plan + implement + review
collab-template-lead = Lead + two workers
collab-template-cross = Implement + cross-review
collab-template-solo = Solo
collab-apply = Apply template
collab-replace = Replace team?
collab-replace-said = This replaces the current team and unsaved edits.
collab-import = Import team
collab-export = Export team
collab-save = Save team
collab-validate = Check setup
collab-add-member = Add member
collab-add-edge = Add relation
collab-member = Member
collab-name = Name
collab-role = Role description
collab-role-plan = Plan and summarize
collab-role-implement = Implement
collab-role-review = Review
collab-role-second = Implement second task
collab-client = Agent
collab-model = Model
collab-effort = Reasoning effort
collab-default = Default
collab-permission = Permission
collab-ro = Read only
collab-ws = Can edit
collab-read-only-reason = Claude and Antigravity are read-only and only see the materials provided to them; only Codex can edit files in an isolated copy.
collab-allow = Allowed paths (one per line)
collab-deny = Forbidden paths (one per line)
collab-maxseconds = Time limit (seconds)
collab-maxtokens = Token limit (optional)
collab-maxactions = Action limit (optional)
collab-entry = Entry
collab-set-entry = Set as entry
collab-delete-member = Remove member
collab-map-scope = Use selected map scope
collab-relation = Relation type
collab-from = From
collab-to = To
collab-assign = Assign
collab-handoff = Handoff
collab-review = Review
collab-rework = Rework
collab-reverse = Reverse
collab-delete-edge = Remove relation
team-send = Send to team

# Team validation and runs
collab-issue-empty = This field cannot be empty.
collab-issue-scope = A writable member needs at least one allowed path not forbidden.
collab-issue-positive = Limit must be positive.
collab-issue-path = Use repository-relative paths or wildcard patterns.
collab-issue-unreachable = This member is unreachable from the entry; add a relation.
collab-issue-member = Choose an existing member.
collab-issue-writer = The entry must reach a writable member.
collab-issue-edge = A relation cannot loop to itself or be duplicated.
collab-issue-review = This member requires a review relation.
collab-issue-invalid = Check the marked team configuration fields.
collab-file-error = Could not read or write the team file.
collab-no-runs = No runs yet
collab-ready = Preparing
collab-running = Running
collab-awaitingconfirmation = Awaiting confirmation
collab-merging = Merging
collab-merged = Merged
collab-blocked = Blocked
collab-failed = Failed
collab-stopped = Stopped
collab-stop = Stop
collab-merge = Merge…
collab-merge-confirm = Confirm merge?
collab-merge-said = Only after confirmation will the proposed changes be merged into your branch.
collab-accepted = Accepted changes
collab-rejected = Out-of-scope changes rejected
collab-directory-changed = Your checkout changed during the run
collab-pair-limit = Round-trip limit reached; returning work
collab-usage = Usage
collab-input-tokens = Input tokens
collab-output-tokens = Output tokens
collab-unknown = Unknown
collab-hidden = (hidden)
collab-summary = Candidate changes
collab-map-steps = Affected map steps

# Team error messages
collab-team-client-unavailable = This agent is unavailable: it is not installed, not signed in, or did not pass its checks.
collab-team-config-invalid = Invalid team configuration
collab-team-disabled = Team collaboration is disabled
collab-team-busy = The team is busy with another operation
collab-team-brief-empty = Select to-dos or enter a brief first
collab-team-project-required = Open a project first
collab-team-candidate-moved = The candidate changed; review again
collab-team-checkout-dirty = Your checkout has pending changes; merge refused
collab-team-confirmation-mismatch = Confirmation is stale; confirm again
collab-team-target-moved = Target branch changed; merge refused
collab-team-not-awaiting-confirmation = This run is not awaiting confirmation
collab-team-action-limit = Action limit reached
collab-team-token-limit = Token limit reached
collab-team-member-timeout = Member time limit reached
collab-team-deadline = Team time limit reached
collab-team-handoff-limit = Handoff limit reached
collab-team-pair-limit = Round-trip limit reached
collab-team-stopped = Run stopped
collab-team-agent-blocked = Member was blocked
collab-team-agent-error = Member encountered an error
collab-team-agent-failed = Member failed to complete work
collab-team-handoff-invalid = Invalid handoff
collab-team-route-invalid = Handoff does not follow team relations
collab-team-review-required = Changes require review
collab-team-interrupted = Run interrupted unexpectedly
collab-team-git-error = Repository operation failed
collab-team-io-error = Could not read or write team data
collab-team-store-error = Team storage failed
collab-team-isolation-unverified = Could not confirm the working copy is isolated; work did not start.
collab-team-round-changed = Round checkout changed unexpectedly
collab-team-session-mismatch = The member could not resume its previous work.
collab-team-state-invalid = Run state does not permit this action
collab-team-redacted = Content hidden
collab-team-server = Team service could not complete the action

# Team editing feedback
collab-run-label = Run
collab-require-review = Require review after work
collab-saved = Team saved

# Team timeline
collab-selected-run = Selected run
collab-seconds = Seconds
collab-actions = Actions

# Team rounds
collab-round = Round

# Team file export
collab-save-before-export = Save the team before exporting.

# Template member names
collab-name-lead = Planner
collab-name-implement = Implementer
collab-name-review = Reviewer
collab-name-second = Second implementer

# Team returned work
collab-returned = Work was returned to a member

collab-merge-accept = Confirm merge

collab-project-storage = Teams are saved per project in the application's own data, not in the repository.

collab-issue-member-id = A member is duplicated or unrecognized; add it again.

collab-issue-version = This team setup comes from an unsupported version.

collab-issue-worktree = Work must take place in an isolated copy.

collab-issue-confirmation = A person must confirm before merging.

collab-issue-file = This team setup file cannot be read.

collab-issue-field = The content or format of this field is incorrect.

collab-send-title = Send to team?

collab-send-confirm = Confirm and start

collab-send-members = Team members for this run

collab-send-brief = Brief preview

collab-send-branch = The team works on a separate branch. Your branch changes only after you confirm the merge.

collab-send-cost = This run will use your agent allowance.

collab-send-changed = The project or team changed. Review it and confirm again.

collab-round-task = Task for this round

collab-round-handoff = Who received the work and why

collab-round-result = Round result

collab-round-title = Round { $number } · { $name } ({ $agent })
collab-team-config-changed = The team changed. Review it and confirm again.
collab-round-return-task = Summarize the work and return the result
collab-discarded = Discarded
collab-discard = Discard…
collab-discard-confirm = Discard this run?
collab-discard-details = This will delete this run’s task branch and working copies, including uncommitted changes in those copies. The run record, events, and out-of-scope patches will be kept.
collab-discard-accept = Discard run
collab-discard-dirty = A working copy had uncommitted changes when it was removed.

# 收尾一：审图修正（界面）
flow-module-link = { $how } { $module }
flow-verb-receive = receives
flow-verb-read = reads
flow-verb-write = writes
flow-verb-configure = configures
flow-verb-use = uses
flow-verb-interrupt = interrupted by
section-summary = { $name }: { $summary }
section-collapse = collapse
section-expand = expand
section-tip = { $summary } ({ $action })
section-tip-shortcut = { $summary } ({ $action }, Alt+{ $number })
decision-review-phase = Review this phase
review-method-manual = Review manually
legend-loop = Loop
search-short = Search
selection-ask-button = Ask
unit-byte = B
unit-kb = KB
unit-mb = MB
neighbour-none = None
neighbour-no-previous = No previous step
neighbour-no-next = No next step
model-effort-phrase = { $name } effort
delivery-note-delivered = Delivered
delivery-note-pending = Not delivered yet
review-evidence-passed = Passed
review-evidence-returned = Sent back
tests-none = None
acceptance-none = None
redline-passed = Passed
redline-expired = Out of date
test-expired = Out of date
phase-delivered-awaiting-review = Delivered, waiting for review
redlines-all-passed = { $total ->
    [one] Passed
   *[other] All { $total } passed
}
redlines-count-passed = { $passed } of { $total } passed
changed-files-outside = { $files }, changes outside scope
role-name-frontend = Front end
role-name-design = Design
pin-breakdown = Pin “Technical breakdown” so it stays open when other sections open
pane-toggle-name = Right pane: properties and chat
pane-toggle-tip = Right pane: properties and chat (Ctrl+I)
redline-failed = Failed
redline-unverified = Not verified
decision-start-phase = You can start this phase

first-map-context-startup = startup
first-map-step-startup = Called at startup by { $macro }
first-map-step-registered = Registered as { $member } and called through it
first-map-step-assigned = Assigned to the { $field } field in { $owner }
first-map-step-armed = Set up by { $macro } in { $owner }
first-map-step-armed-top = Set up by { $macro } at file scope
first-map-step-armed-by = Set up by { $macro }
first-map-step-armed-unnamed = Registered as a callback

first-map-step-handed-via = Handed off by { $owner } via { $via }
first-map-step-handed-argument = Passed to { $via } as an argument in { $owner }
first-map-step-handed-value = Passed as a function pointer by { $owner }
drill-hands-to = Hands off to
drill-handed-from = Handed off by
first-map-step-exported = Exported via { $macro }. No caller found in this project

drill-no-direct-caller = No direct caller
drill-no-direct-callee = No direct call here
drill-handoff-via = via { $via }
drill-handoff-guess = Matched by type; may not run
drill-handoff-lines = Dashed lines show handoffs
drill-handoff-counts = Received from { $from ->
    [one] one function
   *[other] { $from } functions
} · handed off to { $to ->
    [one] one function
   *[other] { $to } functions
}
drill-handoff-pointer = Function pointer
drill-direct-lines = Solid lines show calls
drill-by-type = By type
drill-type-lines = Dotted lines show possible handoffs matched by type
drill-unreviewed-links = These links were inferred from the code and nobody has reviewed them
drill-brief-function = Function

signals-title = Investigate
signals-input = Paste a stack, URL, button label, error text or state key
signals-help = Leave blank for project risks. Enter a commit count to replace the last 7 days. Local analysis only. Remove private data first.
signals-week = Last 7 days
signals-window = Last 1 to 500 non-merge commits
signals-find = Find paths
signals-focus = Inspect selected
signals-clear = Clear overlay
signals-pin = Show on map
signals-noise = External frames
signals-count = Files { $files } · Sites { $nodes } · External frames filtered { $noise }
signals-legend = Red follows stack order. Green marks recent or local file changes, yellow possible omissions and purple structural risks. Dashed links are hints.
signals-nogit = Git history unavailable.
signals-history = Checked { $count } commits. Bulk changes excluded from pairs { $bulk }.
signals-limited = Some files, history or results are missing. Check the source.
signals-missing = Possible omission · Changed → Check
signals-empty = No matches. Try a relative path and line or shorter text.
signals-state = Shared state · Writers and readers
signals-read = Read
signals-write = Write
signals-recent = Recent file commits
signals-emptycatch = Empty exception handler
signals-resource = More acquisitions than releases. Check ownership.
signals-earlyexit = Early exit may skip cleanup
signals-untested = No test reference seen · Callers
signals-candidate = Name match
signals-frame = Next frame
signals-shared = Shared state
signals-emit = Emit event
signals-on = Listen for event
signals-publish = Publish
signals-subscribe = Subscribe
signals-api = API route
signals-request = Request
signals-page = Page
signals-event = Event
signals-topic = Topic
signals-env = Environment variable
signals-message = Process message
signals-probe = Isolated probe · Select functions below first
signals-watch = Record inputs and outputs
signals-program = Absolute path to Python or Node.js
signals-entry = Reproduction script relative to repo
signals-consent = Use trusted scripts in a clean Git checkout. Runs up to 30 seconds in a disposable sandbox. Values may contain private data. The checkout is removed automatically.
signals-required = Select 1–16 functions and fill in both paths.
signals-run = Confirm and run in isolation
signals-success = Run passed, checkout removed · Samples
signals-failed = Run failed, checkout removed · Samples
signals-missed = No return or exception captured

boundary-title = Boundary tests
boundary-select = Shift-drag to select functions for testing
boundary-help = Select 1–16 functions. Test negative numbers, zero, nullable values and type limits without a reproduction script.
boundary-summary = Run total · Passed { $passed } · Failed { $failed } · Review { $review } · Not run { $blocked }
boundary-cleaned = Temporary checkouts removed
boundary-generator-local = Generated locally
boundary-generator-empty = No extra agent cases. Used local rules.
boundary-generator-fallback = Agent unavailable or invalid response. Used local rules.
boundary-generator-agent = Agent cases or expectations
boundary-input = Input
boundary-expected = Expected
boundary-actual = Actual
boundary-failed = Failed
boundary-passed = Passed
boundary-review = Review
boundary-blocked = Not run
boundary-negative = Negative
boundary-zero = Zero
boundary-null = Null
boundary-minimum = Minimum
boundary-maximum = Maximum
boundary-cases = Other cases
boundary-unsupported = Supported targets include Python and Node.js module functions, simple C/C++ and Rust integer functions and IIO rescale arithmetic. Unsupported signatures, overloads and sensitive names are skipped.
boundary-git = Analyze a Git project with a commit first.
boundary-skipped = No eligible function
boundary-compare = Also test the parent commit to compare behavior
boundary-agent = Ask the agent for cases and expectations
boundary-provider = Enabling this shares project code with the selected model and may use credits. Uncheck for local generation.
boundary-local = No chat model selected. Using local rules.
boundary-runtime = Runtimes and compilers · detect or choose
boundary-consent = Use a trusted clean repository. Each build or run in a temporary checkout has a 30-second limit. Results may contain private data.
boundary-count = Select 1–16 functions.
boundary-running = Generating and running tests. Cleanup follows automatically…
boundary-run = Generate and run tests
boundary-basis-previous = Parent commit
boundary-basis-agent = Agent expectation, verify
boundary-basis-type = Declared return type
boundary-basis-test = Existing assertion
boundary-basis-unknown = No independent expectation. Observation only.
boundary-error-runtime = Runtime missing. Choose one manually.
boundary-error-load = Could not load function or module. Check dependencies.
boundary-error-timeout = Call timed out
boundary-error-output = Missing or invalid outcome
boundary-extra = Agent case
boundary-skip-count = Skipped functions { $count }
boundary-native = C/C++ uses Clang and Rust uses rustc. Tests cover signs, overflow and division by zero. IIO conversion tests run without device access.
boundary-tools = Choose python, node, clang, clang++ or rustc.
boundary-basis-checked = Boundary check. Verify the function’s input constraints.
boundary-basis-iio = IIO conversion rules · independent integer calculation
boundary-guarded = Handle input without an unhandled exception or arithmetic fault
boundary-positive = Positive
boundary-minneg = Minimum with −1
boundary-product = Maximum with 2
boundary-fixed = Fixed-point scale
boundary-sign = Sign reversal
boundary-divzero = Division by zero
boundary-overflow = Integer overflow
boundary-conversion = Wrap or integer conversion, verify
boundary-shift = Invalid shift
boundary-nullaccess = Null dereference
boundary-panic = Unhandled exception
boundary-error-clang = Clang not found. Select clang.
boundary-error-rustc = Rust compiler not found. Select rustc.
boundary-error-compile = Build failed. Check dependencies, headers and compiler version.
boundary-error-link = Link failed. Check the Windows SDK, C runtime and linker.
boundary-error-process = Test process exited unexpectedly
boundary-signs = Sign combinations
boundary-guard-count = { $count } failures are guard checks. Verify the allowed inputs.

## Command line on macOS and Linux
paths-not-absolute = { $name } must be an absolute path (starting with /).
paths-no-home = Can't find your home folder. Set HOME, or set COEVON_HOME to the folder where Coevon should keep its files.
paths-cannot-create = Can't create the folder { $path }: { $error }
cbm-no-build = Coevon has no code reader for this platform ({ $platform }), so it can't read code here. Supported: macOS (arm64, x86_64), Linux (x86_64, arm64) and Windows (x64).
cbm-missing = The code reader (CBM { $platform } 0.9.0) wasn't found; it belongs at { $path }. Set COEVON_CBM to the reader, or run the installer again: { $install }
cbm-not-executable = The code reader at { $path } (CBM { $platform } 0.9.0) can't run because it isn't executable. Make it executable with chmod +x, or run the installer again: { $install }
cbm-unverified = { $path } is not the code reader Coevon pins (CBM { $platform } 0.9.0), so for safety it wasn't run. If COEVON_CBM or ARCHMAP_CBM is set, unset it or point it at the pinned reader; otherwise run the installer again: { $install }
open-no-browser = Couldn't open a browser. Open the map page in a browser: { $path }

## Shared page (the offline map build --html writes)
viewer-app-name = Architecture map
viewer-title = { $project } architecture map
viewer-search-placeholder = Search steps, interfaces, files or functions
viewer-search-source-placeholder = Search file names or folder paths
viewer-search = Search
viewer-keys = Keyboard shortcuts
viewer-pane-toggle = Show or hide the properties pane
viewer-pane = Properties pane
viewer-views = Views
viewer-commands = Commands
viewer-source = Source folders
viewer-functions = Functions
viewer-close = Close
viewer-splitter = Resize the properties pane
viewer-properties = Properties
viewer-pane-close = Close the properties pane
viewer-zoom-out = Zoom out
viewer-zoom = Zoom
viewer-zoom-in = Zoom in
viewer-canvas-label = Map canvas: drag to pan, Ctrl+wheel to zoom
viewer-copy-blocked = The browser didn't allow copying. The full text is in the preview on the right; copy it from there.
viewer-nav-toggle = Expand or collapse navigation
viewer-flow-sub = { $counts }, in the order they run
viewer-graph-sub = Every link between stages, steps and interfaces
viewer-no-modules-yet = No interfaces imported yet
viewer-changes-sub-list = { $count ->
    [one] 1 item in the change list
   *[other] { $count } items in the change list
}
viewer-changes-sub-history = { $count ->
    [one] 1 recent change
   *[other] { $count } recent changes
}
viewer-n-stages = { $count ->
    [one] 1 stage
   *[other] { $count } stages
}
viewer-n-steps = { $count ->
    [one] 1 step
   *[other] { $count } steps
}
viewer-n-modules = { $count ->
    [one] 1 interface
   *[other] { $count } interfaces
}
viewer-n-mods = { $count ->
    [one] 1 module
   *[other] { $count } modules
}
viewer-n-interfaces = { $count ->
    [one] 1 interface
   *[other] { $count } interfaces
}
viewer-n-interfaces-short = { $count ->
    [one] 1 interface
   *[other] { $count } interfaces
}
viewer-n-files = { $count ->
    [one] 1 file
   *[other] { $count } files
}
viewer-n-dirs = { $count ->
    [one] 1 folder
   *[other] { $count } folders
}
viewer-n-items = { $count ->
    [one] 1 item
   *[other] { $count } items
}
viewer-n-functions = { $count ->
    [one] 1 function
   *[other] { $count } functions
}
viewer-functions-found = { $count ->
    [one] 1 function
   *[other] { $count } functions
}
viewer-n-hops = { $count ->
    [one] 1 hop
   *[other] { $count } hops
}
viewer-n-pins = { $count ->
    [one] 1 pin
   *[other] { $count } pins
}
viewer-n-selected = { $count ->
    [one] 1 item selected
   *[other] { $count } items selected
}
viewer-selected = Selected { $label } ({ $count ->
    [one] 1 item
   *[other] { $count } items
})
viewer-nothing-selected = Nothing selected
viewer-not-tracing = Not tracing
viewer-downstream-n = Downstream: { $count ->
    [one] 1 place
   *[other] { $count } places
}
viewer-upstream-n = Upstream: { $count ->
    [one] 1 place
   *[other] { $count } places
}
viewer-code-version = Code { $version }
viewer-back-to-overview = Back to the source overview
viewer-source-root = Source root
viewer-open-flow = Open the flow
viewer-downstream = Downstream
viewer-downstream-tip = Trace downstream: what a change here affects
viewer-upstream = Upstream
viewer-upstream-tip = Trace upstream: where its data and conditions come from
viewer-clear = Clear
viewer-clear-tip = Clear the selection, tracing and search
viewer-hide-overview = Hide overview
viewer-show-overview = Show overview
viewer-fit = Fit to window
viewer-collapse-stages = Collapse by stage
viewer-interface-modules = Interfaces
viewer-all-edges = All links
viewer-all-edges-tip = Links between steps and interfaces are normally faint
viewer-copy-all = Copy all ({ $count })
viewer-copy-all-tip = Copy the whole change list for your agent
viewer-clear-list = Empty the list
viewer-add-to-list = Add to list
viewer-add-to-list-tip = Put the selection and the change you wrote into the change list
viewer-copy-order = Copy change order
viewer-main-path = Main path: { $path }
viewer-hands-over = , hands over { $what }
viewer-semi = ;{" "}
viewer-colon = :{" "}
viewer-paren = ({ $text })
viewer-jump-to = Go to { $name }
viewer-main-path-overview = Main path overview
viewer-main-path-legend = Each band is a line of execution; arrows carry what is handed over; red dashed lines are loops
viewer-select-stage = Whole stage
viewer-select-stage-tip = Select every step of this stage
viewer-open-stage-functions = See this stage's functions
viewer-uses-modules = Interfaces it uses: { $names }
viewer-exit = Exit: { $exit }
viewer-side-and-base = Side paths and foundations
viewer-group-other = Other
viewer-no-steps = The map has no steps yet.
viewer-graph-label = Map: { $counts }
viewer-stage-steps = { $steps }: { $titles }
viewer-name-kind = { $name } ({ $kind })
viewer-no-modules-title = No interfaces yet
viewer-no-modules-how = Have your agent run { $command } to import them from CubeMX, an extension or plugin manifest, package.json and the like, or write them by hand from what { $scan } finds.
viewer-import-target = project folder or config file
viewer-irq = IRQ { $priorities }
viewer-used-in-steps = Used in { $count ->
    [one] 1 step
   *[other] { $count } steps
}
viewer-not-linked = Not linked to a step
viewer-pin-table = All pins
viewer-col-pin = Pin
viewer-col-signal = Signal
viewer-col-label = Label
viewer-col-module = Module
viewer-col-mode = Mode
viewer-sort-hint = click a column heading to sort
viewer-change-list = Change list
viewer-list-empty = The list is empty
viewer-list-empty-how = Pick a place in Flow, Map or Interfaces, write how to change it, then choose “Add to list”.
viewer-list-empty-how-2 = Once you have a few, copy them all here for your agent.
viewer-item-note = Note for item { $n }
viewer-goals = Goals: { $goals }
viewer-move-up = Move up
viewer-move-down = Move down
viewer-remove = Remove
viewer-remove-tip = Remove this item
viewer-copy-whole-list = Copy the whole list ({ $count ->
    [one] 1 item
   *[other] { $count } items
})
viewer-recent-changes = Recent changes
viewer-history-empty = After your agent changes the code it runs coevon record; the record shows up here and the steps it touched are marked “changed” on the map.
viewer-recent-mark = changed
viewer-folder-path = Current folder path
viewer-prev-page = Previous page
viewer-next-page = Next page
viewer-source-no-match = No file or folder matches.
viewer-search-results = Search results
viewer-root-files = Files at the root
viewer-browse-by-map = Browse by the map's groups
viewer-file-distribution = Where the files are
viewer-treemap-hint = Area is the number of files, subfolders included · click a block to open its folder
viewer-files-here = Files here
viewer-treemap-label = Treemap of files per folder
viewer-open-submap = Open a subsystem map
viewer-file-path = File path
viewer-relative-path = Relative path
viewer-copy-relative-path = Copy relative path
viewer-copied-relative-path = Copied the relative path
viewer-copy-path-blocked = The browser didn't allow copying; select the file path and copy it yourself.
viewer-back-to-folder = Back to its folder
viewer-up-one-level = Up one level
viewer-top-folders = Top folders
viewer-subfolders = Subfolders
viewer-files = Files
viewer-pick-something = Choose a step or an interface
viewer-pick-how = Shift selects a run of steps; Ctrl adds them one at a time.
viewer-pick-how-2 = Right-click to trace, copy or add to the list.
viewer-interface-module = Interface
viewer-remove-id = Remove { $id }
viewer-remove-from-selection = Remove from the selection
viewer-prop-code = Code
viewer-prop-state = State
viewer-prop-timing = Timing
viewer-prop-settings = Settings
viewer-prop-records = Records
viewer-auto-found = Found automatically: { $at }
viewer-written-in-map = Written in the map
viewer-prop-config = Configuration
viewer-prop-irq = Interrupts
viewer-irq-priority = preemption { $priority }
viewer-irq-sub = sub { $sub }
viewer-prop-via = Via
viewer-prop-used-by = Used by
viewer-prop-match = Names it goes by
viewer-prev-step = Previous step
viewer-before-this = Before this part
viewer-next-step = Next step
viewer-after-this = After this part
viewer-reach = Reach
viewer-reach-sub = traced along data and control flow
viewer-how-to-change = How to change it
viewer-goals-label = Goals
viewer-note-placeholder = What's wrong now and what it should become (you can leave it empty and add it after copying)
viewer-change-order = Change order
viewer-goals-pick = Goals (choose any)
viewer-note = Note
viewer-copy-order-tip = Copy it for your agent
viewer-add-to-list-later = Collect a few and hand them over together
viewer-preview = Preview
viewer-copied-order = Copied the change order; paste it to your agent.
viewer-added-to-list = Added to the change list ({ $count ->
    [one] 1 item
   *[other] { $count } items
}). Copy them all from Changes.
viewer-copied-list = Copied the whole change list ({ $count ->
    [one] 1 item
   *[other] { $count } items
}).
viewer-open-functions = See its functions
viewer-trace-down = Trace downstream
viewer-trace-up = Trace upstream
viewer-add-to-change-list = Add to the change list
viewer-copy-ids = Copy IDs
viewer-copied = Copied: { $text }
viewer-copy-code-locations = Copy code locations
viewer-copied-code-locations = Copied the code locations
viewer-copy-code-location = Copy the code location
viewer-copy-x = Copy { $text }
viewer-show-in-flow = Show in Flow
viewer-show-in-modules = Show in Interfaces
viewer-show-in-graph = Show on the Map
viewer-select-whole-stage = Select the whole stage
viewer-key-esc = Clear search, tracing and selection; close menus
viewer-key-move = Move between steps
viewer-key-range-keys = Shift+Arrow keys / Shift+click
viewer-key-range = Select a run of steps
viewer-key-add-keys = Ctrl+click / Ctrl+Space
viewer-key-add = Add one at a time
viewer-key-trace = Trace downstream / upstream
viewer-copy-whole-change-list = Copy the whole change list
viewer-key-f6 = Move between navigation, content and the properties pane
viewer-key-menu-keys = Shift+F10 / Menu key
viewer-key-menu = Context menu
viewer-key-pan-keys = Map: drag / wheel
viewer-key-pan = Pan
viewer-key-zoom-keys = Map: Ctrl+wheel, + / -, 0
viewer-key-zoom = Zoom, fit to window
viewer-key-drill-in-keys = Double-click a step
viewer-key-drill-in = See the step's functions
viewer-key-drill-up = Go up one level in the functions view
viewer-drill-inferred = worked out from the code
viewer-drill-near = many functions: this page carries only those on the map and their nearest callers and callees
viewer-drill-path = Where you are in the functions view
viewer-crumb-map = Map
viewer-back = Up a level
viewer-copy-location = Copy location
viewer-called-from-n = { $count ->
    [one] Called from 1 place
   *[other] Called from { $count } places
}
viewer-calls-n = { $count ->
    [one] calls 1 function
   *[other] calls { $count } functions
}
viewer-shared-helpers = { $count ->
    [one] 1 shared helper
   *[other] { $count } shared helpers
}: called from many places, so folded
viewer-show-more = Show { $count } more
viewer-not-in-page = { $count ->
    [one] 1 more isn't in this page
   *[other] { $count } more aren't in this page
}
viewer-more-not-drawn = { $count ->
    [one] 1 more not drawn.
   *[other] { $count } more not drawn.
}
viewer-stage-more = This stage has { $count ->
    [one] 1 more function
   *[other] { $count } more functions
} not drawn; enter one of its steps to see all of its functions.
viewer-step-no-functions = This step has no code location down to a function.
viewer-whole-file = Whole file
viewer-whole-file-n = Whole file · { $count ->
    [one] 1 function
   *[other] { $count } functions
}
viewer-file-more = This file has { $count ->
    [one] 1 more function
   *[other] { $count } more functions
} not drawn; you can reach them from the functions that call them.
viewer-function-gone = This page has no such place; the code may have changed.
viewer-belongs-to = Its steps
viewer-copy-fn-order-tip = Copy a change order for this function, to paste to your agent
viewer-lines-note = The lines are calls worked out from the code; nobody has reviewed them.
viewer-open-step-functions = See this step's functions
viewer-first-n = showing the first { $count }
viewer-drill-landing = Choose a stage or a step to see its functions
viewer-drill-landing-hint = You can also double-click a step in Flow, or type a function name in the search box.

## Command line: MCP in any project, connecting agents
mcp-open-a-project = Coevon has no project to look at: { $folder } is your home folder or the root of a drive, which Coevon doesn't draw. Open your agent in a project folder, or add --repo and the project folder to coevon mcp in its MCP settings.
mcp-folder-missing = The project folder to open isn't there: { $folder }
mcp-task-elsewhere = This agent is working on a task and can only look at the task's own worktree, but --repo names { $folder }.
mcp-draft-note = This map was drawn just now from the code. It isn't saved, and in this session it can only be read. Run coevon map in the project to save it and open it in your browser.
mcp-draft-tools = (This project has no map yet: the first call draws one from the code, which takes a few seconds to a minute; this session can only read it.)
mcp-draft-read-only = This project has no saved map, so this session can only read: no records, questions or proposals. Run coevon map in the project to save the map, then reconnect Coevon.
mcp-draft-no-place = There's nowhere to keep the map drawn from the code: { $problem }
mcp-config-scope-unsupported = Only --scope user (your own user-level settings) is supported for now, not { $scope }.
mcp-config-no-program = Coevon can't tell where its own program is, so it can't put it in the settings.
mcp-config-not-utf8 = The path of the coevon program, { $path }, has characters the settings files can't hold.
mcp-config-plan-set = Coevon will be connected to these agents:
mcp-config-plan-remove = Coevon will be removed from these agents:
mcp-config-missing = Not found on this computer; skipped
mcp-config-same = Already connected; nothing to change
mcp-config-nothing-to-remove = No coevon entry; nothing to remove
mcp-config-file = File: { $path }
mcp-config-runs = Runs: { $command }
mcp-config-manual = Coevon can't run its commands for you. Run these in a terminal:
mcp-config-now = Now: { $entry }
mcp-config-now-none = Now: no coevon entry
mcp-config-now-unknown = Now: its settings can't be read
mcp-config-becomes = Becomes: { $entry }
mcp-config-becomes-none = Becomes: no coevon entry
mcp-config-codex-no-folder = Codex's settings folder { $path } isn't there yet. Run Codex once, then run coevon mcp-config again.
mcp-config-not-json = { $path } isn't plain JSON (it may have comments), so Coevon leaves it as it is. Add the coevon entry to mcpServers yourself.
mcp-config-not-object = { $path } doesn't look like Cursor's settings (the top level and mcpServers should both be JSON objects), so Coevon leaves it as it is.
mcp-config-not-toml = { $path } isn't TOML that Coevon can read (or its mcp_servers isn't a table), so Coevon leaves it as it is. Fix it first, or add the coevon section yourself.
mcp-config-cannot-read = Can't read { $path }: { $problem }
mcp-config-cannot-write = Couldn't write { $path }: { $problem }
mcp-config-not-text = it isn't a text file
mcp-config-broken-link = { $path } is a link to a file that isn't there, so Coevon leaves it as it is.
mcp-config-ask = Make these changes? [Y/n]
mcp-config-nothing-changed = Nothing was changed.
mcp-config-not-terminal = There's no terminal here to confirm, so nothing was changed. To make the changes, run it again with --yes, or add the settings above yourself.
mcp-config-done = { $client }: connected.
mcp-config-done-same = { $client }: already connected; nothing changed.
mcp-config-removed = { $client }: coevon removed.
mcp-config-removed-none = { $client }: no coevon entry; nothing to remove.
mcp-config-skipped = { $client }: not found on this computer; skipped.
mcp-config-do-yourself = { $client }: Coevon can't run its commands for you. Run these in a terminal:
mcp-config-left = { $client }: { $why }
mcp-config-claude-failed = Claude Code didn't take the setting: { $problem }
mcp-config-backup = The previous file is backed up at { $path }
mcp-config-restart = Restart these agents (or start a new session) to use Coevon in any project.
mcp-config-none-found = Claude Code, Codex and Cursor weren't found on this computer. Run coevon mcp-config --print and add what it prints yourself.
mcp-config-some-failed = Some agents' settings couldn't be changed; see above.
mcp-config-legacy-hint = Above is the MCP configuration for this project's map. To connect Claude Code, Codex and Cursor to Coevon, run: coevon mcp-config --client all

## Command line: pages that go down to functions
build-drill-unavailable = Couldn't read the functions and calls, so this page goes no further than the steps. { $problem }
build-drill-included = The page carries { $count ->
    [one] 1 function
   *[other] { $count } functions
} and the calls among them, so you can go from a step down to any function.

## Command line: from a folder to its map in one command (coevon map)
oneshot-unknown-language = There is no interface language “{ $lang }”. Choose one of: zh-CN, en, fr, es, ru, ar.
oneshot-not-a-folder = There is no folder { $path }. To map a folder, name it: coevon map path/to/project. For the other commands, see coevon --help.
oneshot-too-broad = { $path } is your home folder, a folder above it or the root of a drive, so it holds far more than one project. Map a project folder instead, such as: coevon map path/to/project. To map it anyway, add --full.
oneshot-out-not-folder = { $path } is a file; --out needs a folder.
oneshot-no-place = Coevon can't tell where to keep the map. { $problem }Name a folder with --out <folder>.
oneshot-place-in-repo = The folder for the map, { $path }, overlaps this repository, and Coevon never writes into a repository. Set COEVON_MAPS to a folder outside it, or name one with --out <folder>.
oneshot-out-in-repo = { $path } is inside this repository, and Coevon never writes into a repository. Name a folder outside it with --out, or leave out --out to use the folder Coevon keeps maps in.
oneshot-kept-unreadable = The map kept for this folder, { $path }, can't be read. Add --refresh to draw a new one; the old file stays beside it.
oneshot-map-unreadable = The map { $path } can't be read: { $problem }
oneshot-map-code-elsewhere = The map says its code is in { $root }, which isn't in { $folder }, so the page shows the map as it is, without reading or checking the code.
oneshot-using-repo-map = Using the repository's own map, docs/arch-map.json
oneshot-repo-map-not-redrawn = A repository's own map is never redrawn, so --refresh doesn't apply to it; it was used as it is.
oneshot-using-kept-map = Using the map kept for this folder: it may have changes from a person or an agent. To draw it again from the code, add --refresh (the current map stays beside it).
oneshot-kept-backup = The earlier map was kept as { $path }.
oneshot-large = This repository is too large to read all of its code at once, so the map is a folder overview. To see a part of it in detail, map a subfolder, such as: coevon map { $example }. To read all of it, add --full.
oneshot-large-no-drill = This repository is too large to read all of its functions at once, so the page goes no further than the steps. Add --full to include them.
oneshot-no-reader = The code reader can't be used, so the map is a folder overview without functions. { $problem }
oneshot-no-code = Nothing here could go on a map as functions (it may all be tests, examples or a language the code reader doesn't know), so the map is a folder overview.
oneshot-problems = The map and the code don't match in { $count ->
    [one] 1 place
   *[other] { $count } places
}; the page shows the map as it is:
oneshot-problems-more = …and { $count } more
oneshot-stage-counting = Counting the files
oneshot-stage-page = Making the page
oneshot-done = { $project }: { $stages ->
    [one] 1 stage
   *[other] { $stages } stages
}, { $steps ->
    [one] 1 step
   *[other] { $steps } steps
}, { $files ->
    [one] 1 file
   *[other] { $files } files
}, { $seconds } s. Page: { $path }
oneshot-done-overview = Folder overview of { $project }: { $stages ->
    [one] 1 stage
   *[other] { $stages } stages
}, { $steps ->
    [one] 1 step
   *[other] { $steps } steps
}, { $files ->
    [one] 1 file
   *[other] { $files } files
}, { $seconds } s. Page: { $path }
oneshot-page-drawing = Drawing the map of { $project }…
oneshot-page-drawing-note = This page turns into the map as soon as it is ready.
oneshot-page-stopped = Drawing the map of { $project } was stopped
oneshot-page-stopped-note = Run coevon map again to draw it.
oneshot-page-failed = The map of { $project } couldn't be drawn

## coevon trace, coevon report
trace-need = Say what went wrong, in quotes: coevon trace "the error message or the URL". For a stack or a log, send it on standard input, such as: coevon trace - < error.log
trace-brief-title = Problem in { $project }:
trace-brief-ask = Read these places first instead of searching the whole project. They come from static analysis, so confirm the cause in the code before you change anything. Then make the smallest fix, and say what you changed and how to check it.
viewer-found = Trace
viewer-found-sub = From what went wrong to the code behind it
viewer-found-start = Look here first
viewer-found-next = Connected code
viewer-found-links = How it connects
viewer-found-none = Nothing in the code matches this.
viewer-found-none-how = Try the exact error text, a URL path, or the lines of the stack that name your own files.
viewer-found-mount = Matched after leaving out { $prefix }, which looks like the prefix the app is served under.
viewer-found-template = Matched to a message whose variable parts are filled in when it runs.
viewer-found-limited = Not every file or link was checked. There may be more.
viewer-found-static = Found by reading the code. Nothing was run, so confirm the cause before you change anything.
viewer-found-step = On the map: { $step }
viewer-found-near = Same file as { $step }
viewer-found-recent = { $count ->
    [one] 1 recent commit
   *[other] { $count } recent commits
}
viewer-found-uncommitted = Changed, not committed
viewer-found-together = { $changed } was changed. { $missing } usually changes with it, but did not this time.
viewer-found-calls = Calls
viewer-found-copy = Copy for an AI tool
viewer-found-copied = Copied. Paste it into your AI tool.
viewer-found-show = Show on the map
report-title = Change report for { $project }, compared with { $base }
report-nothing = Nothing has changed since { $base }. To report on commits already made, name an earlier one, such as: coevon report --since HEAD~1
report-no-git = A change report needs a Git repository: Git is how Coevon knows what changed.
report-no-first-commit = This project has no commit yet, so there is nothing to compare with. Commit it once, and later changes can be reported.
report-no-commit = There is no commit { $commit } here.
report-allow-outside = { $path } is not inside the project. Give --allow a path from the project’s folder.
report-testing = Running your test: { $command }
report-test-not-started = The test could not be started. { $problem }
viewer-report = Change report
viewer-report-sub = What changed, what it may affect, and what was checked
viewer-report-ok = Only allowed files were changed, and your test passed.
viewer-report-look = Check it before you accept it. Some questions below are still open.
viewer-report-stop = Don’t accept this yet. See what is marked below.
viewer-report-what = What changed
viewer-report-file-changed = Changed
viewer-report-file-new = New
viewer-report-file-deleted = Deleted
viewer-report-affects = What it may affect
viewer-report-uses = uses { $name }
viewer-report-affects-none = No other function was found that calls what changed. Calls decided while the app runs can be missing.
viewer-report-unread = The functions could not be read, so what it affects is unknown.
viewer-report-scope = Did it keep to the allowed files?
viewer-report-scope-in = { $count ->
    [one] Yes. The 1 changed file is allowed.
   *[other] Yes. All { $count } changed files are allowed.
}
viewer-report-scope-out = { $count ->
    [one] No. 1 file outside the limit was changed:
   *[other] No. { $count } files outside the limit were changed:
}
viewer-report-scope-none = No limit was set, so this can’t be judged. Add --allow with a file or folder to set one.
viewer-report-scope-stale = The saved limit no longer matches the map, so this can’t be judged. Choose the allowed features again.
viewer-report-split-index = The staged and working versions of these files differ. Tests run on the working copies. Review the staged changes before committing.
viewer-report-test = Did the test pass?
viewer-report-test-none = No test was run, so nothing here shows that it works. Add --test "your test command" to run one.
viewer-report-test-ok = Passed: { $command } ({ $seconds } s)
viewer-report-test-bad = Failed: { $command } (exit code { $code })
viewer-report-try = Try it yourself
viewer-report-try-routes = These addresses run code that changed. Open the page that uses them and repeat the action once:
viewer-report-try-none = Open the app and repeat what you asked for once. Then refresh and check that it still holds.
viewer-report-static = Written from Git and the code, without an AI model. It does not judge whether the change does what you wanted.
viewer-report-copy = Copy the report
viewer-report-copied = Report copied.
viewer-report-scope-setup = Coevon’s own setup adds instructions, hooks and a map. If you have just set it up, commit those files and they will not be listed again.
guard-blocked = Blocked. This edit is not allowed.
guard-locked = Locked file: { $file }
guard-allowed = Allowed only: { $scope }
guard-protected = Rule files and the map file cannot be unlocked
guard-unreadable = The allowed files could not be read
guard-changed = The map or the project changed. Choose again what may be edited.
guard-patch = Not every path in the patch could be checked
guard-only-edit = Only the chosen files may be edited. Creating, deleting or moving files is not allowed.
guard-event = The editing tool and the file could not be checked
guard-outside = The path is outside this workspace
guard-none = Nothing has been chosen to be editable yet
commit-blocked = { $count ->
    [one] This commit was stopped. { $count } file is outside the allowed ones:
   *[other] This commit was stopped. { $count } files are outside the allowed ones:
}
commit-how = Ask the AI tool to put these files back, or choose again yourself what may change: coevon init --agents --allow
commit-no-map = The Coevon map is gone, so this commit was not checked against the limit.
finish-title = Coevon change report: { $verdict }
finish-files = { $count ->
    [one] { $count } file was changed.
   *[other] { $count } files were changed.
}
finish-test = Your test: { $result }
finish-no-test = No test was run.
finish-during-test = These files changed during the test. Any changes still present will be reviewed at the next Stop.
finish-page = Full report: { $path }
finish-failed = Coevon could not write the change report: { $problem }
finish-too-long = it took too long for this project. Run coevon report yourself.
guide-agent-commit-taken = This project already has its own commit check ({ $path }). Coevon left it alone. To add this check as well, put the line below into it and run the command again without --commits:
    { $line }
finish-in = All of them are allowed.
finish-out = { $count ->
    [one] { $count } file is outside the allowed ones:
   *[other] { $count } files are outside the allowed ones:
}
viewer-blocked-connected = Blocked, and connected to the allowed files: the limit may be too tight
viewer-blocked-other = Blocked, with no direct link to the allowed files: the tool may have drifted
viewer-blocked-edit = Edit
viewer-blocked-create = Create
viewer-blocked-delete = Delete
viewer-blocked-move = Move
viewer-blocked-times = Attempts: { $count }
viewer-blocked-via = Connected through { $name }
viewer-blocked-note = The edit guard records which file a tool tried to change. The tool does not say why. Links come from the code and the map, so check the file before you allow it.
viewer-report-no-change = No file was changed.
blocked-title = Blocked edits
blocked-files = Files: { $count }. Connected to the allowed ones: { $connected }
blocked-allow = Allow this file
blocked-allow-tip = Adds just this file, from the tool’s next edit on. It stays allowed until you choose the editable features again.
blocked-allowed = { $file } can now be edited.
viewer-widened-title = Explicitly allowed
blocked-reason-placeholder = Reason for allowing this file (optional, shown in reports)
blocked-reason-invalid = Enter a single line of up to 240 characters, or omit the reason.
blocked-source-cli = Command line
blocked-source-desktop = Desktop app
blocked-actor = Local account { $name }
blocked-prior-edits = Blocked edits before approval: { $count } ({ $tools })
blocked-reason = Reason: { $reason }
finish-widened = Explicitly allowed files: { $count }
blocked-audit-damaged = Some approval records are missing or damaged. New approvals are paused. Back up widened.jsonl and choose the editable features again.
blocked-audit-missing = Files in the current limit without a matching approval record: { $count }.
blocked-audit-legacy = Older record, possibly from an earlier limit
blocked-offer-changed = The limit, file or blocked edits changed. Review the current list before trying again.
blocked-read-failed = Could not read the local guard records. Check the saved limit and reopen Changes.
guide-commit-in-use = This commit hook was changed or belongs to another checkout or map. Coevon left it intact. Review { $path } before enabling commit checks.
finish-state-unreadable = The saved report state is unreadable or too large. Coevon skipped the automatic test. Check finish-state.json or reconfigure automatic reports.
finish-config-unreadable = Coevon couldn't read finish.json. No automatic test ran. Check the report settings and try again.
viewer-blocked-unavailable = Edit unavailable. Check for a missing file, a link or a different path.
blocked-log-damaged = Some refusal records are damaged. Approvals are paused. Back up blocked.jsonl, clear the refusals and retry the edit.
map-project-docs-unsafe = Cannot create the map here. Check that docs is a regular directory and the destination has not been redirected.
blocked-clear = Clear records
blocked-clear-tip = Forgets these blocked edits. The limit stays as it is.
blocked-not-offered = This file can’t be allowed one by one: { $file }. Choose the editable features again instead.
finish-blocked = Blocked edits, by file: { $count }. Connected to the allowed files: { $connected }

## 各系统自己的说法 · What each system calls things

menu-reveal-files = Show in Folder
menu-reveal-finder = Show in Finder
tasks-open-in-files = Open in Files
tasks-open-in-finder = Open in Finder
tasks-tests-can-only-run-unix = Tests run one program directly, without a shell. For a command with pipes or &&, put it in a script file and enter that here.
engine-installation-incomplete-unix = The installation is incomplete: the coevon program is missing. Please reinstall.
host-installation-incomplete-unix = The installation is incomplete: the coevon-host program is missing. Please reinstall.
mac-menu-file = File
mac-menu-edit = Edit
mac-menu-view = View
mac-menu-project = Project
mac-menu-window = Window
mac-menu-help = Help
mac-menu-about = About Coevon
mac-menu-services = Services
mac-menu-hide = Hide Coevon
mac-menu-others = Hide Others
mac-menu-all = Show All
mac-menu-quit = Quit Coevon
mac-menu-close = Close Window
mac-menu-undo = Undo
mac-menu-redo = Redo
mac-menu-cut = Cut
mac-menu-copy = Copy
mac-menu-paste = Paste
mac-menu-delete = Delete
mac-menu-select = Select All
mac-menu-minimize = Minimize
mac-menu-zoom = Zoom
mac-language-again = Open Coevon again to turn the window's layout round too
mac-menu-front = Bring All to Front
mac-menu-sidebar = Show or Hide Sidebar
mac-menu-decisions = What Waits for You
first-map-drafted = First map drafted. Stages: { $stages }, steps: { $steps }, source files: { $files }, within reach of a step: { $covered }, without functions: { $without }. { $seconds } s
first-map-overviewed = Folder overview made. Stages: { $stages }, steps: { $steps }, folders: { $folders }, files: { $files }. { $seconds } s
setup-name-the-map = Name the project's own map first, with --map <file>
setup-not-in-a-task = The connection to coding tools can't be changed from inside a task
setup-path-unsafe = The path has characters that a shell command can't hold safely, so the edit guard can't be installed
setup-windsurf-apart = Windsurf keeps its settings per person. Run this on its own: coevon connect --client windsurf --apply
