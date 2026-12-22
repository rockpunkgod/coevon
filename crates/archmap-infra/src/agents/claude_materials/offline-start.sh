# Starts Claude Code inside the sandbox, where it has no network and no login. Arguments: a port on this computer that
# is known to answer, the folder for disposable state, Claude Code, and its own arguments.
port=$1 state=$2
shift 2
if (exec 3<>"/dev/tcp/127.0.0.1/$port") 2>/dev/null; then
    echo 'The sandbox unexpectedly reached the network' >&2
    exit 90
fi
printf '%s\n' '{"archmap_offline":true}'
export HOME=$state CLAUDE_CONFIG_DIR=$state/client TMPDIR=$state/tmp CLAUDE_CODE_TMPDIR=$state/tmp
export CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1 API_TIMEOUT_MS=5000 CLAUDE_CODE_MAX_RETRIES=0
mkdir -p "$CLAUDE_CONFIG_DIR" "$TMPDIR" || exit 91
printf '%s\n' '{"type":"user","message":{"role":"user","content":"Offline startup fixture."}}' | "$@" 2>/dev/null
exit "${PIPESTATUS[1]}"
