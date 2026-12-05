"""Move only the test HWND to an already configured monitor; never change display settings."""
import sys,json,ctypes
ctypes.windll.user32.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4))
import win32api,win32gui,win32con
def info(hwnd):
    m=win32api.MonitorFromWindow(hwnd,win32con.MONITOR_DEFAULTTONEAREST)
    desc=win32api.GetMonitorInfo(m);settings=win32api.EnumDisplaySettings(desc['Device'],-1)
    return dict(device=desc['Device'],monitor=list(desc['Monitor']),window=list(win32gui.GetWindowRect(hwnd)),dpi=ctypes.windll.user32.GetDpiForWindow(hwnd),nominal_hz=settings.DisplayFrequency)
def move(hwnd,suffix):
    for h,dc,rect in win32api.EnumDisplayMonitors():
        desc=win32api.GetMonitorInfo(h)
        if desc['Device'].endswith(suffix):
            win32gui.SetWindowPos(hwnd,0,rect[0]+80,rect[1]+80,1360,870,win32con.SWP_NOZORDER)
            return
    raise RuntimeError('Requested monitor not found')
if __name__=='__main__':
    h=int(sys.argv[1]);before=info(h)
    if len(sys.argv)>2:move(h,sys.argv[2]);__import__('time').sleep(.5)
    print(json.dumps(dict(before=before,after=info(h))))

