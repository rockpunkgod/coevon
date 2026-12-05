"""Compare CLI import summaries, modules, merge upserts and preservation against the frozen legacy executable."""
from pathlib import Path
import argparse
import hashlib
import json
import os
import subprocess
import sys
import tempfile

ROOT=Path(__file__).resolve().parents[2]
def fixtures(project):
    values={
        'board/config.ioc':"""Mcu.Name=Unit
Mcu.IP0=USART2
Mcu.IP1=DMA
Mcu.IP2=GPIO
Mcu.IP3=FREERTOS
Mcu.IP4=RCC
Mcu.Pin0=PA2
Mcu.Pin1=PB3
Mcu.Pin2=VP_FREERTOS_VS_Test
USART2.BaudRate=115200
USART2.IPParameters=BaudRate
PA2.Signal=USART2_TX
PA2.Mode=Asynchronous
PB3.Signal=GPIO_Output
PB3.GPIO_Label=LED
VP_FREERTOS_VS_Test.Mode=Mode1
VP_FREERTOS_VS_Test.Signal=FREERTOS_VS_Test
NVIC.USART2_IRQn=true:3:0
NVIC.EXTI5_IRQn=true:2:1
NVIC.Spurious_IRQn=true:1:0
NVIC.SysTick_IRQn=true:2:1
Dma.Request0=USART2_TX
Dma.USART2_TX.1.Instance=DMA1_Stream1
Dma.USART2_TX.1.Direction=DMA_MEMORY_TO_PERIPH
Dma.USART2_TX.1.Mode=DMA_NORMAL
Dma.USART2_TX.1.Priority=DMA_PRIORITY_HIGH
FREERTOS.Tasks01=sensor,3,256,run_task
FREERTOS.Queues01=sample,5,8
RCC.SYSCLKFreq_Value=168000000
RCC.PLLN=84
""",
        "board/drv.c":"""void MX_USART2_UART_Init(void) {
    huart2.Instance = USART2;
}
void USART2_IRQHandler(void) {}
void MX_GPIO_Init(void) {}
void MX_DMA_Init(void) {}
void SystemClock_Config(void) {}
Uart console_port(&huart2);
auto names = { console_port, {"console-channel"} };
""",
        "browser/manifest.json":{"name":"Web <示例>", "manifest_version":3,"background":{"service_worker":"worker.js","type":"module"},
            "content_scripts":[{"js":["inject.js"],"matches":["https://example.invalid/*"],"all_frames":True}],
            "action":{"default_popup":"popup.html"},"options_ui":{"page":"options.html"},"side_panel":{"default_path":"side.html"},
            "devtools_page":"tools.html","permissions":["storage"],"optional_permissions":["tabs.query"],
            "host_permissions":["https://example.invalid"],"commands":{"signal":{"suggested_key":{"default":"Ctrl+K"}}}},
        "vscode/package.json":{"displayName":"测试编辑器","name":"editor","engines":{"vscode":"*"},"main":"main.js","activationEvents":["onStartupFinished"],
            "contributes":{"commands":[{"command":"ext.signal","title":"信号"}],"views":{"explorer":[{"id":"tree","name":"定义"}]},
            "customEditors":[{"viewType":"capture"}],"configuration":{"properties":{"ext.value":{"markdownDescription":"保留汉字"}}},
            "languages":[{"id":"lang","extensions":[".x"]}],"keybindings":[{"command":"ext.signal","key":"ctrl+k"}]}},
        "vscode/main.js":"function activate() {}",
        "figma/manifest.json":{"name":"排版","main":"plugin.js","api":"1.0","ui":"ui.html","editorType":["figma"]},
        "figma/ui.html":"<p>ui</p>", "figma/plugin.js":"const plugin=1;",
        "obsidian/manifest.json":{"id":"note","name":"笔记","minAppVersion":"1.2"},"obsidian/main.ts":"export class App {}",
        "package/package.json":{"name":"包","bin":{"signal":"run.js"},"scripts":{"start":"node run.js","trace":"t"*111},"dependencies":{"mqtt":"*","express":"*"},
            "devDependencies":{"electron":"*","mqtt":"^1","unused":"*"}},"package/run.js":"console.log(1)",
        "python/pyproject.toml":"""[project]
name="温度"
dependencies=["httpx>=1","PySide6[all]","ignore"]
[project.scripts]
sensor="foo:read"
[project.entry-points."sensor.ports"]
custom="foo:factory"
""",
        "tree/board.overlay":"""/* config */
&uart1 {
    status = "okay";
    sensor: input@a {
        compatible = "dev,sensor";
        frequency = <400000>;
    };
};""",
        "compose/docker-compose.test.yml":"""services:
  db:
    image: pg
  worker:
    command: ["run", "once"]
    environment:
      STAGE: dev
    depends_on:
      db:
        condition: service_started
    ports: ["1212:1212"]
""",
        "plugin/.claude-plugin/plugin.json":{"name":"只读插件"},"plugin/skills/demo/SKILL.md":"---\nname: signal\ndescription: '信号说明'\n---\n开发",
        "plugin/skills/demo/scripts/read.py":"print(3)","plugin/commands/go.md":"---\ndescription: go\n---\ncommand",
        "plugin/agents/actor.md":"---\ndescription: act\n---\naction",
        "plugin/hooks/hooks.json":{"hooks":{"PostToolUse":[{"matcher":"Read","hooks":[{"command":"python ${CLAUDE_PLUGIN_ROOT}/hooks/note.py"}]}]}},
        "plugin/hooks/note.py":"print(7)","plugin/.mcp.json":{"mcpServers":{"demo":{"command":"demo-runner","args":["--stdio"]}}},
        "plugin/.claude/settings.json":{"hooks":{"Stop":[{"hooks":[{"command":"echo stopped"}]}]}},
        "skip/package.json":"{invalid","skip/target/package.json":{"name":"excluded"}}
    for file,data in values.items():
        path=project/file
        path.parent.mkdir(parents=True,exist_ok=True)
        path.write_text(json.dumps(data,ensure_ascii=False) if isinstance(data,dict) else data,encoding="utf8")

def compare(executable, workspace):
    env=dict(os.environ,PYTHONUTF8="1",ARCHMAP_DATA_DIR=str(workspace/"data"))
    project=workspace/"project"
    fixtures(project)
    docs=project/"docs";docs.mkdir()
    path=docs/"arch-map.json"
    model={"root":".","project":"导入目标","stages":[],"history":[{"note":"preserve"}],
            "modules":[{"id":"usart2","name":"旧","what":"手工说明","via":["bus"],"match":["own"]},{"id":"bus","name":"保留"}]}
    def reset():path.write_text(json.dumps(model,ensure_ascii=False),encoding="utf8")
    reset()
    def call(prefix,args):
        proc=subprocess.run(prefix+["--map",str(path),"import",*args],cwd=project,env=env,capture_output=True,timeout=90)
        if proc.returncode:raise RuntimeError((proc.stdout+proc.stderr).decode("utf8","replace"))
        return proc.stdout.decode("utf8").replace("\r\n","\n")
    outcomes={}
    old=[sys.executable,str(ROOT/"scripts/archmap.py")]
    native=[str(executable)]
    for name in ["board","browser","vscode","figma","obsidian","package","python","tree","compose","plugin","."]:
        args=[str(project/name),"--root",str(project),"--json"]
        def get(prefix):
            text=call(prefix,args);i=text.index("\n[")
            return text[:i],json.loads(text[i:])
        a,b=get(old),get(native)
        assert a[0]==b[0],(name,"console",a[0],b[0])
        assert a[1]==b[1],(name,"modules",a[1],b[1])
        digest=hashlib.sha256(json.dumps(a[1],sort_keys=True,ensure_ascii=False).encode("utf8")).hexdigest()
        outcomes[name]={"modules":len(a[1]),"sha256_sorted_json":digest}
    def merged(prefix):
        reset()
        first=call(prefix,[str(project/"board"),"--merge"])
        second=call(prefix,[str(project/"board"),"--merge"])
        return first,second,json.loads(path.read_bytes())
    a,b=merged(old),merged(native)
    assert a==b,("merge",a,b)
    assert a[2]["modules"][0]["what"]=="手工说明" and "own" in a[2]["modules"][0]["match"] and a[2]["modules"][0]["via"]==["bus"]
    outcomes["merge"]={"new_and_repeat":"equal","hand_edits_preserved":True}
    for label, prior in (
        ("retired", {**model,"retired":{"usart2":"bus"}}),
        ("bound", {**model,"modules":[{"id":"usart2","name":"已绑定","anchors":[{"id":"a1","kind":"file","file":"board/drv.c"}],"code":["board/drv.c"]}]}),
    ):
        path.write_text(json.dumps(prior,ensure_ascii=False),encoding="utf8")
        before=path.read_bytes()
        result=subprocess.run([*native,"--map",str(path),"import",str(project/"board"),"--merge"],env=env,cwd=project,capture_output=True,timeout=30)
        assert result.returncode and path.read_bytes()==before, label
        outcomes[label]={"native_status":"declined","unchanged_map":True}
    return outcomes

if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("--exe",required=True,type=Path)
    p.add_argument("--output",type=Path)
    args=p.parse_args()
    with tempfile.TemporaryDirectory(prefix="archmap-config-import-") as temp:
        report=compare(args.exe.resolve(),Path(temp))
    text=json.dumps(report,ensure_ascii=False,indent=2)
    if args.output:args.output.write_text(text+"\n",encoding="utf8")
    print(text)

