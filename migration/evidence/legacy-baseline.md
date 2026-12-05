# Original Windows behavior baseline, 2026-11-29

Revision 5f7d383 and the v3.1 specification commit b18fd98 differ only by docs/v3.1-rust-edition.md. The recorded program is the original Python/C# implementation in a detached worktree. The Windows Python runtime was 3.13.15 and the .NET SDK was 11.0.100. No app installation was changed.

|Original program check|Result|
|---|---|
|python -X utf8 -m unittest discover -s tests -v|50 tests, 125.594 s, OK, including the Windows directory redirect case|
|dotnet run --file tests/DispatchParameters.cs|exit 0|
|dotnet run --file tests/BusinessPlan.cs|exit 0|
|dotnet build win/ArchMap.csproj -c Release -r win-x64 -p:ArchMapBuildRoot=<local-test-output>/|0 warnings, 0 errors|
|python -X utf8 tests/codex_mcp_smoke.py|Two runs: external Codex workspace-write/never MCP claim persisted, zero model turns. Harness exit 1 both times, WinError 32 deleting the temporary codex directory. Do not report this probe as passed.|

The synthetic oracle in ../oracle/semantic_cli.py records fourteen CLI invocations on an isolated map. The recorded stdout, stderr, status, new files and file digests are in ../oracle/semantic-cli.json. Running the same fourteen invocations a second time against Python reproduced the observations. This fixture deliberately disables CBM, sets temporary application-data and activity directories and uses no user project data.

Real design review invocation: the installed configure-claude-code-guard.ps1 verified the local proxy, then the Claude CLI ran with the original guarded environment and read-only tools. The account returned a weekly usage limit. No independent design or acceptance verdict was produced. The actual Gemini research report is included separately. These describe original behavior and research and do not authorize production cutover.
