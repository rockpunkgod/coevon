# Coevon AppKit preview

On a Mac with the Xcode command-line tools installed, build the matching Rust
host and create a new unsigned development bundle:

~~~sh
cargo build --locked -p archmap-host --bin coevon-host
sh desktop/macos/build.sh "$PWD/target/debug/coevon-host" "/tmp/Coevon.app"
open "/tmp/Coevon.app"
~~~

1. Open the project's map with **Open Project Map…**. Use **File → Open Map
   with a Repository…** when the map is stored outside the Git directory.
2. Open **Dispatch queue…**, select the map steps, and add them. Include or
   exclude each queue entry and edit its instructions before reviewing.
3. If strict workflow is off, choose **Enable strict workflow…**. **Prepare dispatch…** shows only
   included entries. Review roles, files, dependencies, required tests, and
   run limits. Changing them requires a fresh local permissions check.
4. Select an existing worktree on the left for stage changes, required test
   evidence, review, and acceptance. Integration is a separate confirmation
   of the host's reviewed snapshot. No confirmation should move the original
   repository until explicitly applied.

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
