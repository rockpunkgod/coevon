"""Record an actual copied CubeIDE make TU and compare the legacy/Rust compiler facts."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile


def run(args, cwd, env=None, check=True):
    result = subprocess.run(args, cwd=cwd, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=180)
    if check and result.returncode:
        raise RuntimeError((result.stdout+result.stderr).decode("utf8",errors="replace")[-3000:])
    return result


def digest(path):
    with path.open("rb") as fp:
        return hashlib.file_digest(fp,"sha256").hexdigest()


def main():
    p=argparse.ArgumentParser()
    for arg in ("sample","make","driver","clangd","rust","legacy","scratch-parent","report"):
        p.add_argument("--"+arg, type=Path, required=True)
    a=p.parse_args()
    paths={k:v.resolve() for k,v in vars(a).items()}
    sample=paths["sample"]
    src="Core/Src/main.c"
    evidence={"source_project":sample.name, "source_ioc_sha256":digest(next(sample.glob("*.ioc"))),
              "tu_sha256":digest(sample/src),"generated_rule_sha256":digest(sample/"Debug/Core/Src/subdir.mk")}
    for f in sample.rglob("*"):
        if f.is_symlink() or f.is_junction():
            raise ValueError("Select a plain CubeIDE source directory")
    with tempfile.TemporaryDirectory(dir=paths["scratch_parent"],prefix="cube-probe-") as tmp:
        repo=Path(tmp)/"project"
        shutil.copytree(sample,repo,ignore=shutil.ignore_patterns(".git","*.o","*.d","*.su","*.cyclo","*.elf","*.map","*.list"))
        build=repo/"Debug"
        rule=build/"Core/Src/subdir.mk"
        data=rule.read_bytes()
        old=sample.as_posix().encode()
        if old in data:
            rule.write_bytes(data.replace(old,repo.as_posix().encode()))
        env=os.environ.copy()
        env["PATH"]=os.pathsep.join([str(paths["driver"].parent),str(paths["make"].parent),env["PATH"]])
        compiled=run([paths["make"],"-B","-f","Core/Src/subdir.mk","Core/Src/main.o"],build,env)
        evidence["gcc_exit"]=compiled.returncode
        if not (build/"Core/Src/main.o").is_file():raise ValueError("No object emitted")
        lines=compiled.stdout.decode("utf8",errors="replace").splitlines()
        commands=[l for l in lines if l.startswith("arm-none-eabi-gcc ")]
        if len(commands)!=1:raise ValueError("Expected one real GCC invocation for the selected TU")
        command=subprocess.list2cmdline([str(paths["driver"])])+commands[0][len("arm-none-eabi-gcc"):]
        db=build/"compile_commands.json"
        db.write_text(json.dumps([{"directory":str(build),"file":str(repo/src),"command":command}]),"utf8")
        (repo/".gitignore").write_text("*.o\n*.d\n*.su\n*.cyclo\n","utf8")
        run(["git","init","-q"],repo)
        run(["git","-c","core.autocrlf=false","add","--all"],repo)
        run(["git","-c","user.name=ArchMap harness","-c","user.email=harness@localhost","-c","commit.gpgsign=false","commit","-q","-m","Isolated generated compiler command"],repo)
        lines=(repo/src).read_text("utf-8-sig").splitlines()
        line,col=next((n+1,s.index("HAL_Init();")+1) for n,s in enumerate(lines) if "HAL_Init();" in s)
        common=[str(paths["driver"]),str(paths["clangd"]),src,str(line),str(col)]
        legacy=[sys.executable,paths["legacy"],"--repo",str(repo),"clangd-check","--database",db,"--driver",common[0],"--clangd",common[1],"--file",src,"--line",common[3],"--column",common[4]]
        native=[paths["rust"],repo,db,*common]
        results={}
        for key,args in (("legacy",legacy),("rust",native)):
            r=run(args,repo,check=False)
            value=json.loads(r.stdout.decode("utf8"))
            if value["status"] not in ("ok","partial"):raise ValueError(f"{key}: {value['error']}")
            d=value["data"]
            results[key]=(d,value["snapshot"])
            evidence[key]={"status":value["status"],"exit":r.returncode,"symbols":len(d["symbols"]),
                           "definitions":len(d["definitions"]),"relations":len(d["relations"]),
                           "missing_headers":d["missing_headers"],"diagnostics":len(d["diagnostics"]),
                           "driver":d["driver_version"],"clangd":value["snapshot"]["engine_version"],
                           "target":d["target"],"coverage":value["snapshot"]["coverage"]}
        compared=("file","symbols","definitions","relations","diagnostics","missing_headers","exit_code",
                  "omitted_gcc_reporting_flags","driver_version","target","evidence","certainty")
        for key in compared:
            if results["legacy"][0][key]!=results["rust"][0][key]:raise ValueError(f"Legacy/Rust mismatch: {key}")
        snapshot_fields = ("repo_path", "root", "commit", "worktree_fingerprint",
                           "build_context_fingerprint", "engine", "engine_version", "index_id", "coverage")
        for key in snapshot_fields:
            if results["legacy"][1][key] != results["rust"][1][key]:
                raise ValueError(f"Legacy/Rust snapshot mismatch: {key}")
        evidence["matched_snapshot_fields"] = list(snapshot_fields)
        d=results["rust"][0]
        if not d["symbols"] or not d["definitions"] or not d["relations"]:raise ValueError("Expected real definition and caller")
        evidence.update({"matched_fields":list(compared),"target_definition":d["relations"][0]["to"],
                         "scope":"One translation unit in the copied CubeIDE Debug configuration"})
    a.report.write_text(json.dumps(evidence,indent=2,ensure_ascii=False)+"\n","utf8")
    print(json.dumps(evidence,ensure_ascii=False))


if __name__=="__main__":
    main()

