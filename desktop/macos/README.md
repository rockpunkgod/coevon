# Coevon AppKit preview

On a Mac with the Xcode command-line tools installed, build the matching Rust
host and create a new unsigned development bundle:

~~~sh
cargo build --locked -p archmap-host --bin coevon-host
sh desktop/macos/build.sh "$PWD/target/debug/coevon-host" "/tmp/Coevon.app"
open "/tmp/Coevon.app"
~~~

To open a specific map and Git checkout from a terminal (paths can contain
spaces), pass absolute local paths. Opening is not dispatch or approval:

~~~sh
open -n "/tmp/Coevon.app" --args --map "/absolute/project map.json" --repo "/absolute/repository"
~~~

1. Open the project's map with **Open Project Map…**. Use **File → Open Map
   with a Repository…** when the map is stored outside the Git directory.
2. Open **Dispatch queue…**, select the map steps, and add them. Include or
   exclude each queue entry and edit its instructions before reviewing.
3. If strict workflow is off, choose **Enable strict workflow…**. **Prepare dispatch…** shows only
   included entries. Review roles, files, dependencies, required tests, and
   run limits. Changing them requires a fresh local permissions check.
4. A successful dispatch selects the worktree opened by the host, not the
   newest-looking row. Select another worktree to inspect its own round,
   changes, tests and acceptance. Review sheets name the worktree and round.
5. Acceptance prepares a preview; it does not apply it. Integration requires
   a commit message and, when applicable, separate consent to write the
   external map. **Discard preview…** closes even an unusable preview without
   writing Git or the external map.

The bundled host is the decision-maker. In this preview, an unverified Unix
execution environment still blocks automated stages; the AppKit window does not
change that gate.

## Native smoke test

From a macOS session with a working WindowServer:

~~~sh
sh desktop/macos/smoke.sh "/tmp/Coevon.app"
~~~

The program must show the native AppKit window and use the bundled real host
with a disposable Git repository. The smoke test verifies the external
map/workspace pairing (including spaces and non-ASCII names), selects two map
steps through the native queue, excludes one, opens a review for the remaining
step, and cancels. It checks that the original HEAD, working tree, and worktree
count are unchanged. It does not run a model, approve a review, claim native
executor confinement, or test Retina/accessibility on physical hardware.
