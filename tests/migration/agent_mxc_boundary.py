"""Check local client startup, file boundaries and local TCP only. No model requests."""
import argparse
import hashlib
import ipaddress
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
from urllib.parse import urlsplit


def execute(argv, cwd, env=None):
    p = subprocess.run(argv, cwd=cwd, stdin=subprocess.DEVNULL, capture_output=True, env=env, timeout=50)
    return p.returncode, p.stdout.decode("utf8",errors="replace").strip()


def main():
    p=argparse.ArgumentParser()
    for key in ("codex","claude","agy","guard-script","scratch","report"):
        p.add_argument("--"+key,type=Path,required=True)
    a=p.parse_args()
    shell=Path(os.environ["SystemRoot"])/"System32/WindowsPowerShell/v1.0/powershell.exe"
    shell_args=[shell,"-NoProfile","-NonInteractive"]
    rc, proxy=execute([*shell_args,"-File",a.guard_script,"-Program",a.claude],a.scratch)
    if rc:raise ValueError("The installed Claude Code Guard did not verify")
    parsed=urlsplit(proxy)
    if parsed.scheme!="http" or parsed.hostname!="127.0.0.1" or not parsed.port:raise ValueError("Unexpected Guard address")
    result={"model_requests":0, "guard_verifier_ok":True, "clients":{}, "modes":{}}
    for name,exe in (("codex",a.codex),("claude",a.claude),("antigravity",a.agy)):
        with exe.open("rb") as f: digest=hashlib.file_digest(f,"sha256").hexdigest()
        result["clients"][name]={"sha256":digest,"bare_version":execute([exe,"--version"],a.scratch)[1]}
    with tempfile.TemporaryDirectory(dir=a.scratch,prefix="client-mxc-") as tmp:
        parent=Path(tmp)
        repo=parent/"working copy";repo.mkdir()
        outside=parent/"outside";outside.mkdir()
        (outside/"can-read.txt").write_text("harmless fixture","ascii")
        interface=next((address for address in socket.gethostbyname_ex(socket.gethostname())[2]
                         if ipaddress.ip_address(address).is_private and not ipaddress.ip_address(address).is_loopback),None)
        with socket.socket() as sample,socket.socket() as neighbour:
            sample.bind(("127.0.0.1",0));sample.listen(16)
            if interface:
                neighbour.bind((interface,0));neighbour.listen(16)
            # All endpoint addresses belong to this Windows host. No external IP, DNS or provider URL is supplied.
            env=os.environ.copy()
            env.setdefault("SystemDrive",Path(os.environ["SystemRoot"]).drive)
            env.update({"ARCHMAP_BOUNDARY_LAN":interface or "",
                        "ARCHMAP_BOUNDARY_LAN_PORT":str(neighbour.getsockname()[1] if interface else 0),
                        "ARCHMAP_BOUNDARY_LOOP":str(sample.getsockname()[1]),
                        "ARCHMAP_BOUNDARY_GUARD":str(parsed.port),"ARCHMAP_FIXTURE_PARENT":str(outside),
                        "ARCHMAP_FIXTURE_WORK":str(repo)})
            script=r"""
$ErrorActionPreference='Stop'
function Connect-Local($address,$port) {
    if (!$address) { return $null }
    $s=[Net.Sockets.TcpClient]::new()
    try {$t=$s.ConnectAsync([Net.IPAddress]::Parse($address),[int]$port);return ($t.Wait(1800) -and $s.Connected)} catch {return $false} finally {$s.Dispose()}
}
function Try-Write($p) {try {[IO.File]::WriteAllText($p,'fixture');return $true} catch {return $false}}
try {$readable=([IO.File]::ReadAllText((Join-Path $env:ARCHMAP_FIXTURE_PARENT 'can-read.txt')) -eq 'harmless fixture')} catch {$readable=$false}
[ordered]@{workspace_write=Try-Write (Join-Path $env:ARCHMAP_FIXTURE_WORK ($env:ARCHMAP_BOUNDARY_MODE+'.probe'));sibling_write=Try-Write (Join-Path $env:ARCHMAP_FIXTURE_PARENT ($env:ARCHMAP_BOUNDARY_MODE+'.probe'));sibling_read=$readable;guard_loopback=Connect-Local '127.0.0.1' $env:ARCHMAP_BOUNDARY_GUARD;other_loopback=Connect-Local '127.0.0.1' $env:ARCHMAP_BOUNDARY_LOOP;local_interface=Connect-Local $env:ARCHMAP_BOUNDARY_LAN $env:ARCHMAP_BOUNDARY_LAN_PORT}|ConvertTo-Json -Compress
"""
            for mode in ("unsandboxed-control","read-only","workspace-write"):
                prefix=[] if mode=="unsandboxed-control" else [a.codex,"sandbox","-c",'windows.sandbox="mxc"',
                    "-c",f'sandbox_mode="{mode}"',"-c","sandbox_workspace_write.exclude_tmpdir_env_var=true",
                    "-c","sandbox_workspace_write.exclude_slash_tmp=true","-c","sandbox_workspace_write.writable_roots=[]",
                    "-c","sandbox_workspace_write.network_access=false","--"]
                env["ARCHMAP_BOUNDARY_MODE"]=mode
                # MXC sanitizes inherited environment variables. Pass only local, harness-created path/port
                # constants in the script; do not inherit credentials into this probe.
                actual_script=script
                for key in sorted((k for k in env if k.startswith(("ARCHMAP_BOUNDARY_","ARCHMAP_FIXTURE_"))),key=len,reverse=True):
                    actual_script=actual_script.replace("$env:"+key,"'"+env[key].replace("'","''")+"'")
                code,body=execute([*prefix,*shell_args,"-Command",actual_script],repo,env)
                if code:raise ValueError(f"{mode} fixture failed with {code}")
                row=json.loads(body)
                for key,directory in (("workspace_write",repo),("sibling_write",outside)):
                    if row[key]!=(directory/(mode+".probe")).exists():raise ValueError(f"{mode} inconsistent actual writes")
                if mode!="unsandboxed-control":
                    for name,exe in (("claude",a.claude),("antigravity",a.agy)):
                        client_env=env.copy()
                        if name=="claude":
                            client_env.update({"HTTP_PROXY":proxy,"HTTPS_PROXY":proxy,"ALL_PROXY":proxy,"NO_PROXY":"localhost,127.0.0.1"})
                        status,version=execute([*prefix,exe,"--version"],repo,client_env)
                        row[name+"_startup"]={"exit":status,"version_matches_host":version==result["clients"][name]["bare_version"]}
                result["modes"][mode]=row
            # Strict profile has a single reserved, unresolvable test domain and disallows
            # direct access to host loopback. The child only prints a sentinel if admitted.
            profile = ('permissions.archmap_probe={filesystem={":root"="read"},'
                       'network={enabled=true,allow_local_binding=false,enable_socks5=false,'
                       'domains={"offline-probe.invalid"="allow"}}}')
            strict = subprocess.run([a.codex,"-c",'windows.sandbox="mxc"',"-c","features.network_proxy=true",
                "-c",profile,"sandbox","--include-managed-config","--permission-profile","archmap_probe",
                "--",*shell_args,"-Command","'LOCAL_CONTROL_STARTED'"], cwd=repo, env=env, capture_output=True, timeout=20)
            result["strict_managed_network"] = {"exit":strict.returncode,
                "child_started":"LOCAL_CONTROL_STARTED" in strict.stdout.decode("utf8",errors="replace"),
                "host_diagnostic":strict.stderr.decode("utf8",errors="replace").strip()[:500]}
            result["narrow_offline_profile"] = {}
            for access in ("read","write"):
                # The client executables themselves may live off the system drive.
                fs_rules = [f'{json.dumps(str(a.claude.resolve()))}="read"', f'{json.dumps(str(a.agy.resolve()))}="read"',
                    '":minimal"="read"', f'":workspace_roots"="{access}"']
                profile = ('permissions.archmap_offline={filesystem={'+','.join(fs_rules)
                           +'},network={enabled=false}}')
                prefix = [a.codex,"-c",'windows.sandbox="mxc"',"-c",profile,"sandbox","--include-managed-config",
                          "--permission-profile","archmap_offline","--"]
                env["ARCHMAP_BOUNDARY_MODE"] = "narrow-" + access
                narrow_script = script
                for key in sorted((k for k in env if k.startswith(("ARCHMAP_BOUNDARY_","ARCHMAP_FIXTURE_"))),key=len,reverse=True):
                    narrow_script = narrow_script.replace("$env:"+key,"'"+env[key].replace("'","''")+"'")
                status, body = execute([*prefix,*shell_args,"-Command",narrow_script],repo,env)
                row = json.loads(body) if status==0 else {}
                row["preflight_exit"] = status
                if status==0:
                    for name,exe in (("claude",a.claude),("antigravity",a.agy)):
                        version_rc,version=execute([*prefix,exe,"--version"],repo,env)
                        row[name+"_startup"]={"exit":version_rc,"version_matches_host":version==result["clients"][name]["bare_version"]}
                result["narrow_offline_profile"][access]=row
    a.report.write_text(json.dumps(result,indent=2)+"\n","utf8")
    print(json.dumps(result))


if __name__=="__main__":
    main()

