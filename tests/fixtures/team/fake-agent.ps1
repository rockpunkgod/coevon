$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
[Console]::InputEncoding = [Text.UTF8Encoding]::new($false)
$q = [Console]::In.ReadToEnd() | ConvertFrom-Json
function Emit($value) { [Console]::WriteLine((ConvertTo-Json -Depth 20 -Compress -InputObject $value)) }
function Route($to,$kind) { @{to=$to;kind=$kind;task="Task for $to";files=@('self-reported-only')} }
function WriteFile($name,$value) {
    [IO.File]::WriteAllText((Join-Path $pwd $name),$value,[Text.UTF8Encoding]::new($false))
}
$session = if ($q.resume) { $q.resume } else { "$($q.run)-$($q.member)-$($q.round)" }
$mode = $q.brief.original
if ($mode -eq 'nonzero') { exit 17 }
if ($mode -eq 'invalid-event') { [Console]::WriteLine('{'); exit 0 }
if ($mode -eq 'wrong-session' -and $q.repair) { $session = 'wrong' }
$audit = @{member=$q.member;round=$q.round;cwd=$pwd.Path;start=$q.start;resume=$q.resume;brief=$q.brief;repair=$q.repair;permission=$q.permission;allow=$q.allow;deny=$q.deny}
# Publish the PID before initialization, so the crash test can open the running process.
if ($mode -eq 'silent') { WriteFile 'fake-agent.pid' $PID.ToString() }
switch ($q.client) {
    'codex' { Emit @{type='thread.started';thread_id=$session;ledger=$audit} }
    'claude' {
        Emit @{type='system';subtype='init';session_id=$session;ledger=$audit;cwd=$pwd.Path;model=$q.model
            permissionMode='dontAsk';tools=@('StructuredOutput');mcp_servers=@();skills=@();plugins=@()}
    }
    'antigravity' { Emit @{event='init';conversation_id=$session;ledger=$audit} }
}
if ($mode -eq 'silent') {
    [Console]::Out.Flush()
    Start-Sleep -Seconds 60
}
if ($mode -eq 'no-terminal') { exit 0 }
$delivery = @{status='done';summary="Finished $($q.member)";files=@('fiction');next=@()}
if ($mode -eq 'five') {
    switch ($q.member) {
        'lead' { if ($q.round -eq 1) { $delivery.next=@((Route backend assign)) } }
        'backend' {
            if (!$q.resume) {
                WriteFile 'backend/logic' 'first'
                WriteFile 'backend/unreported' 'accepted'
                WriteFile 'forbidden' 'excluded'
                $delivery.next=@((Route frontend handoff))
            } else {
                if ((Get-Content -Raw tests/result) -ne 'tested' -or (Get-Content -Raw frontend/view) -ne 'shown') { throw 'stale rework checkout' }
                WriteFile 'backend/logic' 'revised'
                $delivery.next=@((Route review review))
            }
        }
        'frontend' {
            if ((Get-Content -Raw backend/logic) -ne 'first' -or (Get-Content -Raw forbidden) -ne 'original') { throw 'incorrect backend candidate' }
            WriteFile 'frontend/view' 'shown'
            $delivery.next=@((Route tester handoff))
        }
        'tester' { WriteFile 'tests/result' 'tested'; $delivery.next=@((Route review review)) }
        'review' {
            if ($q.round -eq 5 -and !$q.repair) { $delivery='{' }
            elseif ($q.round -eq 5) { $delivery.next=@((Route backend rework)) }
            else { $delivery.next=@((Route lead handoff)) }
        }
    }
} elseif ($mode -in @('bad','wrong-session')) { $delivery='{' }
elseif ($mode -eq 'illegal') { $delivery.next=@((Route nowhere assign)) }
elseif ($mode -eq 'branch') { git switch -q -c unexpected }
elseif ($mode -eq 'commit') { git -c user.name=Fake -c user.email=fake@example.invalid commit --allow-empty -qm unexpected }
elseif ($mode -eq 'readonly-write') { WriteFile 'unauthorized' 'bad' }
elseif ($mode -eq 'scope') {
    [IO.File]::WriteAllBytes((Join-Path $pwd forbidden),[byte[]](0,1,2,255))
    Move-Item -LiteralPath 'backend/move' -Destination 'private-moved'
    WriteFile 'private-moved' 'rewritten after rename'
    WriteFile 'backend/staged' 'staged-only'
    git add -- backend/staged
    WriteFile 'backend/staged' 'base'
    Remove-Item -LiteralPath 'backend/delete'
    WriteFile 'backend/new' 'allowed'
} elseif ($mode -eq 'link-and-preview') {
    # Index-only link works even on a machine without symlink privileges.
    $blob = git rev-parse 'HEAD:backend/logic'
    git update-index --add --cacheinfo "120000,$blob,backend/link"
    WriteFile 'large-denied' ('x' * 65536)
    WriteFile 'backend/logic' 'modified'
} elseif ($mode -eq 'second edit') { WriteFile 'backend/logic' 'other candidate' }
else { WriteFile 'backend/logic' 'modified' }
$content = if ($delivery -is [string]) { $delivery } else { ConvertTo-Json -Compress -Depth 8 $delivery }
switch ($q.client) {
    'codex' { Emit @{type='item.completed';item=@{type='agent_message';text=$content}}; Emit @{type='turn.completed'} }
    'claude' {
        function Stream($event) { Emit @{type='stream_event';session_id=$session;event=$event} }
        $invalid = $delivery -is [string]
        $callInput = if ($invalid) { @{} } else { $delivery }
        $json = ConvertTo-Json -Compress -Depth 8 $callInput
        $call = @{type='tool_use';id="toolu_$($q.round)";name='StructuredOutput';input=@{}}
        $message = @{type='message';role='assistant';model=$q.model;id="msg_$($q.round)";content=@()}
        Stream @{type='message_start';message=$message}
        Stream @{type='content_block_start';index=0;content_block=$call}
        foreach ($part in @($json.Substring(0,1),$json.Substring(1))) {
            Stream @{type='content_block_delta';index=0;delta=@{type='input_json_delta';partial_json=$part}}
        }
        Stream @{type='content_block_stop';index=0}
        Stream @{type='message_delta';delta=@{stop_reason='tool_use';stop_sequence=$null}}
        Stream @{type='message_stop'}
        $call.input = $callInput
        $message.content = @($call)
        $message.stop_reason = 'tool_use'
        Emit @{type='assistant';session_id=$session;message=$message}
        $receipt = @{type='tool_result';tool_use_id=$call.id;is_error=$invalid;content=$(if ($invalid) { 'Invalid handoff' } else { 'Structured output received.' })}
        Emit @{type='user';session_id=$session;message=@{role='user';content=@($receipt)}}
        $result = @{type='result';session_id=$session;subtype='success';is_error=$false;result=$content}
        if (!$invalid) { $result.structured_output = $delivery }
        Emit $result
    }
    'antigravity' { Emit @{event='result';result=@{conversation_id=$session;status='SUCCESS';response=$content}} }
}
