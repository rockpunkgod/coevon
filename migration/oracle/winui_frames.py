"""Capture original WinUI query/idle/WGC evidence in an isolated build, using the native fixture protocol."""
import argparse
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import threading
import time
from baseline_files import BASELINE, extract_original


def summary(values):
    rows=sorted(values)
    if not rows:return {}
    return {key:round(rows[round((len(rows)-1)*q)],3) for key,q in (("p50",.50),("p95",.95),("p99",.99))}


def app_screenshot(hwnd,path):
    from windows_capture import WindowsCapture
    capture=WindowsCapture(window_hwnd=hwnd,cursor_capture=False,draw_border=False)
    ready=threading.Event()
    @capture.event
    def on_frame_arrived(frame,control):
        if not ready.is_set():
            frame.save_as_image(str(path))
            ready.set()
    @capture.event
    def on_closed():
        pass
    ctrl=capture.start_free_threaded()
    try:
        if not ready.wait(timeout=8):raise RuntimeError("No composited window frame")
    finally:
        ctrl.stop()


def run(app, original, work, count, monitor_id, helpers, button, input_driver, wheel):
    sys.path.insert(0,str(helpers))
    from monitor import move,info
    from windowframes import WindowFrames
    from pywinauto import Desktop,mouse
    import win32api, win32con, win32gui, win32process
    out=work/f"legacy-{count}-{monitor_id}"
    out.mkdir()
    if count == 19:
        project = work/"archmap-project"
        extract_original(project, ["scripts", "win", "assets", "docs/arch-map.json"])
        path = project/"docs/arch-map.json"
        document = json.loads(path.read_bytes())
        assert sum(len(stage["nodes"]) for stage in document["stages"]) == 19
        title = document["project"]
    else:
        project=work/f"map{count}"
        project.mkdir(exist_ok=True)
        path=project/"arch-map.json"
        stages=[dict(id="S"+str(i),main=True,name="业务段 "+str(i),
                     nodes=[dict(id=f"S{i}N{j}",title=f"业务步骤 {i}/{j}",what="中文说明，工作流核查。") for j in range(20)])
                for i in range(count//20)]
        title = f"{count} 节点帧时间"
        path.write_text(json.dumps(dict(schema=2,project=title,stages=stages),ensure_ascii=False,indent=2),encoding="utf8")
    env=dict(os.environ, PYTHONUTF8="1",PYTHONDONTWRITEBYTECODE="1",LOCALAPPDATA=str(work/"local"),
             ARCHMAP_DATA_DIR=str(work/"data"),ARCHMAP_ACTIVITY_ROOT=str(work/"data/activity"),ARCHMAP_TASKS=str(work/"tasks"))
    launch=time.monotonic()
    child=subprocess.Popen([str(app),str(path),"--view","graph","--size","1360x870"],cwd=app.parent,env=env)
    hwnd=None
    try:
        window=Desktop(backend="uia").window(process=child.pid,title_re=re.escape(title)+r" — 架构地图$")
        window.wait("visible ready",timeout=70)
        hwnd=window.handle;window.set_focus()
        ready=time.monotonic()
        before=info(hwnd);move(hwnd,monitor_id);time.sleep(.7)
        after=info(hwnd)
        page=window.child_window(auto_id="PageTitle",control_type="Text")
        flow=window.child_window(title="流程",control_type="ListItem").wrapper_object()
        flow.click_input()
        deadline=time.monotonic()+15
        while page.window_text()!="流程" and time.monotonic()<deadline:time.sleep(.05)
        if page.window_text()!="流程":raise RuntimeError("Physical flow navigation did not change the page")
        clicked=time.monotonic()
        window.child_window(title="全图",control_type="ListItem").wrapper_object().click_input()
        deadline=time.monotonic()+12
        while page.window_text()!="全图" and time.monotonic()<deadline:time.sleep(.05)
        if page.window_text()!="全图":raise RuntimeError("Map did not become visible")
        time.sleep(.8)
        app_screenshot(hwnd,out/"before.png")
        def cpu():
            v=win32process.GetProcessTimes(int(child._handle))
            return (v["UserTime"]+v["KernelTime"])/1e7
        idle_start=cpu();time.sleep(10);idle_cpu=cpu()-idle_start
        rss=win32process.GetProcessMemoryInfo(int(child._handle))["WorkingSetSize"]
        left,top,right,bottom=win32gui.GetWindowRect(hwnd)
        origin=(left+round((right-left)*.42),top+round((bottom-top)*.50))
        win32api.SetCursorPos(origin)
        if win32gui.GetAncestor(win32gui.WindowFromPoint(origin),2)!=hwnd:
            raise RuntimeError("The intended physical input point is outside the isolated test HWND")
        vx, vy, vw, vh = (win32api.GetSystemMetrics(i) for i in (76, 77, 78, 79))
        def pointer(x, y):
            if input_driver == "cursor":
                win32api.SetCursorPos((x,y))
            else:
                flags = win32con.MOUSEEVENTF_MOVE | win32con.MOUSEEVENTF_ABSOLUTE | 0x4000
                win32api.mouse_event(flags,round((x-vx)*65535/(vw-1)),round((y-vy)*65535/(vh-1)),0,0)
        observer=WindowFrames(hwnd)
        wall=time.time_ns()/1e6
        seen=[]
        try:
            down = win32con.MOUSEEVENTF_LEFTDOWN if button == "left" else win32con.MOUSEEVENTF_MIDDLEDOWN
            up = win32con.MOUSEEVENTF_LEFTUP if button == "left" else win32con.MOUSEEVENTF_MIDDLEUP
            win32api.mouse_event(down,0,0,0,0)
            start=time.monotonic();i=0
            while time.monotonic()-start<10:
                phase=i%100;delta=phase if phase<50 else 100-phase
                seen.append(time.perf_counter_ns())
                pointer(origin[0]+delta*2,origin[1]+delta)
                if wheel and i%120==0:win32api.mouse_event(win32con.MOUSEEVENTF_WHEEL,0,0,120 if i//120%2==0 else -120,0)
                i+=1;time.sleep(max(0,start+(i/240)-time.monotonic()))
        finally:
            win32api.mouse_event(up,0,0,0,0)
        stop=time.time_ns()/1e6
        capture=observer.finish(out,wall,stop,summary)
        app_screenshot(hwnd,out/"after.png")
        with (out/"inputs.csv").open("w",newline="") as stream:
            writer=csv.writer(stream);writer.writerow(["qpc_ns"]);writer.writerows((v,) for v in seen)
        report={"baseline_commit":BASELINE,"implementation":"original C# WinUI/Win2D + archived Python","nodes":count,
                "map_sha256":hashlib.sha256(path.read_bytes()).hexdigest(),"exe_sha256":hashlib.sha256(app.read_bytes()).hexdigest(),
                "dll_sha256":hashlib.sha256((app.parent/"ArchMap.dll").read_bytes()).hexdigest(),
                "python_entry_sha256":hashlib.sha256((original/"scripts/archmap.py").read_bytes()).hexdigest(),
                "monitor":{"before":before,"after":after},"title":window.window_text(),"isolated_data_root":True,
                "launch_to_visible_ready_ms":round((ready-launch)*1000,3),"launch_to_first_verified_click_ms":round((clicked-launch)*1000,3),
                "first_verified_action":"physical click flow from graph; verified native PageTitle. Includes 0.7s monitor move settle and UIA lookup.",
                "idle_seconds":10,"idle_cpu_seconds":round(idle_cpu,3),"idle_rss_bytes":rss,
                "drag_button":button,"input_driver":input_driver,"wheel_every_120":wheel,
                "input_count":len(seen),"input_interval_ms":summary([(b-a)/1e6 for a,b in zip(seen,seen[1:])]),
                "pan_start_wall_ms":wall,"pan_stop_wall_ms":stop,"window_capture":capture,
                "raw_sha256":{f.name:hashlib.sha256(f.read_bytes()).hexdigest() for f in out.iterdir() if f.is_file()},
                "cache":"Fresh process, uncontrolled OS file cache, existing Windows user and display configuration"}
        (out/"profile.json").write_text(json.dumps(report,indent=2,ensure_ascii=False),encoding="utf8")
        print(count,monitor_id,capture["distinct_canvas_intervals_ms"],capture["consecutive_distinct_canvas_frames"],flush=True)
    finally:
        if hwnd:win32gui.PostMessage(hwnd,win32con.WM_CLOSE,0,0)
        elif child.poll() is None:child.terminate()
        child.wait(timeout=15)


if __name__=="__main__":
    ap=argparse.ArgumentParser()
    ap.add_argument("--baseline-build",type=Path,required=True,help="Original b18fd98 Release directory containing ArchMap.exe and WinUI DLLs")
    ap.add_argument("--helpers",type=Path,required=True,help="Directory holding the exact native WGC capture's windowframes.py and monitor.py")
    ap.add_argument("--out",type=Path,required=True,help="New isolated test directory")
    ap.add_argument("--case",action="append",choices=["19:DISPLAY1","100:DISPLAY2","1000:DISPLAY1","1000:DISPLAY2"])
    ap.add_argument("--button",choices=["left","middle"],default="left",help="Original WinUI normally pans using primary-button drag")
    ap.add_argument("--input-driver",choices=["cursor","mouse-event"],default="cursor")
    ap.add_argument("--no-wheel",action="store_true")
    args=ap.parse_args()
    work=args.out.resolve();work.mkdir(exist_ok=False)
    app_dir=work/"app"
    shutil.copytree(args.baseline_build.resolve(),app_dir)
    original=work/"original"
    extract_original(original,["scripts","assets"])
    (app_dir/"engine.json").write_text(json.dumps({"python":sys.executable,"script":str(original/"scripts/archmap.py"),"data_dir":str(work/"data")}),encoding="utf8")
    for case in args.case or ["100:DISPLAY2","1000:DISPLAY1","1000:DISPLAY2"]:
        count,device=case.split(":")
        run(app_dir/"ArchMap.exe",original,work,int(count),device,args.helpers.resolve(),args.button,args.input_driver,not args.no_wheel)

