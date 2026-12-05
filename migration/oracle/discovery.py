"""Replay scan and draft on a mixed Python/MCU/plugin project. Old and new executables run separately."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
SOURCES = {
    "firmware.c": """int main(void) {
    xTaskCreate(work_task, "work", 512, NULL, 2, NULL);
    HAL_NVIC_SetPriority(USART3_IRQn, 5, 0);
    HAL_UART_Transmit_DMA(&huart3, data, 8);
}
void USART3_IRQHandler(void) {
    HAL_UART_IRQHandler(&huart3);
}
void SysTick_Handler(void) {
}
""",
    "plugin.ts": """export function activate(ctx: Context) {
    vscode.commands.registerCommand("demo.run", handle);
}
""",
    "app.py": """def worker():
    requests.get('https://demo.test/path')
    os.getenv('ARCHMAP_TEST')
if __name__ == '__main__':
    worker()
""",
    "Drivers/third.c": "void TIM2_IRQHandler(void) {}\n",
    "node_modules/ignored.ts": "export function activate(ctx: Context) {}\n",
}


def main(exe):
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp) / "混合项目"
        root.mkdir()
        for rel,src in SOURCES.items():
            path=root/rel
            path.parent.mkdir(exist_ok=True)
            path.write_text(src, encoding="utf-8")
        old=[sys.executable, "-B", "-X", "utf8", str(ROOT/"scripts/archmap.py")]
        new=[str(exe.resolve())]
        def run(cmd,*args,expect=0,bridge=False):
            env = dict(os.environ, PYTHONUTF8="1", PYTHONDONTWRITEBYTECODE="1",
                       ARCHMAP_PYTHON_ONLY="0" if bridge else "1", ARCHMAP_CLI=new[0])
            proc=subprocess.run([*cmd,*args],cwd=root,text=True,encoding="utf-8",capture_output=True,
                                env=env)
            assert proc.returncode==expect, (args,proc.stdout,proc.stderr)
            return proc.stdout
        for variant in [[],["--all"]]:
            a=run(old,"scan",*variant)
            b=run(new,"scan",*variant)
            assert sorted(a.splitlines())==sorted(b.splitlines()),(set(a.splitlines())-set(b.splitlines()),set(b.splitlines())-set(a.splitlines()))
        draft=json.loads(run(old,"draft")); other=json.loads(run(new,"draft"))
        assert draft==other, (draft,other)
        out=root/"draft.json"
        run(new,"draft","--out",str(out))
        assert json.loads(out.read_bytes())==draft
        keep=out.read_bytes()
        run(new,"draft","--out",str(out),expect=1)
        assert out.read_bytes()==keep

        (root/"ranked.py").write_text("import os\n" + "".join(
            f"os.getenv('ENV_{n:02d}')\n" for n in reversed(range(22))), encoding="utf-8")
        (root/"interrupt.inc").write_text("USART3_IRQHandler:\n    ret\n", encoding="utf-8")
        (root/"Drivers/large.c").write_bytes(b" " * 2_000_001)
        for variant in [[], ["--all"]]:
            reference = run(old, "scan", *variant)
            assert reference == run(new, "scan", "--legacy-output", *variant)
            assert reference == run(old, "scan", *variant, bridge=True)

        link = root / "linked.py"
        try:
            link.symlink_to("app.py")
        except OSError as error:
            if getattr(error, "winerror", None) != 1314:
                raise
            print("source symlink exercise skipped: Windows did not grant creation privileges")
        else:
            reference = run(old, "scan")
            assert "linked.py:" in reference
            assert "linked.py:" not in run(new, "scan")
            run(new, "scan", "--legacy-output", expect=1)
            assert reference == run(old, "scan", bridge=True)
        print("scan default/with vendors, complete draft, exclusive create and legacy output verified")


if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("exe",type=Path)
    main(parser.parse_args().exe)
