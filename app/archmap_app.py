"""架构地图 desktop app (Windows 11 style, PyQt6).

    pythonw archmap_app.py [docs/arch-map.json | project folder] [--select C6--C9] [--view graph]

Reads the map through the arch-map engine and redraws in place whenever the
map file changes (an agent ran build or record). --shot PNG renders the window
to an image and exits (for checking the UI).
"""
import argparse
import ctypes
import os
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from PyQt6.QtCore import QRectF, Qt, QTimer  # noqa: E402
from PyQt6.QtGui import QColor, QGuiApplication, QIcon, QPainter, QPixmap  # noqa: E402
from PyQt6.QtWidgets import QApplication, QStyleFactory  # noqa: E402


def app_icon():
    icon = QIcon()
    for size in (16, 24, 32, 48, 64, 256):
        pm = QPixmap(size, size)
        pm.fill(Qt.GlobalColor.transparent)
        p = QPainter(pm)
        p.setRenderHint(QPainter.RenderHint.Antialiasing)
        s = size / 18
        for (x, y), c in zip(((1, 1), (10, 1), (1, 10), (10, 10)), ('#0063b1', '#038387', '#8764b8', '#ca5010')):
            p.setPen(Qt.PenStyle.NoPen)
            p.setBrush(QColor(c))
            p.drawRoundedRect(QRectF(x * s, y * s, 7 * s, 7 * s), 2 * s, 2 * s)
        p.end()
        icon.addPixmap(pm)
    return icon


def main():
    parser = argparse.ArgumentParser(prog='archmap-app')
    parser.add_argument('map', nargs='?', help='docs/arch-map.json 或项目目录')
    parser.add_argument('--select', help='打开时选中，如 C10 或 C6--C9')
    parser.add_argument('--view', choices=['flow', 'graph', 'modules', 'changes'])
    parser.add_argument('--trace', choices=['down', 'up'], help='打开时就追踪下游或上游')
    parser.add_argument('--shot', help='把窗口画成图片后退出（检查界面用）')
    parser.add_argument('--size', default='1440x900')
    args = parser.parse_args()
    if sys.platform == 'win32':
        try:
            ctypes.windll.shell32.SetCurrentProcessExplicitAppUserModelID('ArchMap.Desktop')
        except Exception:
            pass
    QGuiApplication.setHighDpiScaleFactorRoundingPolicy(Qt.HighDpiScaleFactorRoundingPolicy.PassThrough)
    app = QApplication(sys.argv[:1])
    app.setApplicationName('arch-map')
    app.setApplicationDisplayName('架构地图')
    app.setOrganizationName('arch-map')
    if 'windows11' in [s.lower() for s in QStyleFactory.keys()]:
        app.setStyle('windows11')
    app.setWindowIcon(app_icon())
    from window import MainWindow
    path = None
    if args.map:
        p = Path(args.map)
        path = p / 'docs' / 'arch-map.json' if p.is_dir() else p
    win = MainWindow(path)
    w, h = (int(x) for x in args.size.lower().split('x'))
    win.resize(w, h)
    mica = (os.environ.get('ARCHMAP_MICA', '1') != '0' and sys.platform == 'win32' and sys.getwindowsversion().build >= 22621 and not args.shot)
    if mica:
        win.setAttribute(Qt.WidgetAttribute.WA_TranslucentBackground)
        win.setProperty('mica_requested', True)
    if args.view:
        win.view = args.view
        win.state['view'] = args.view
        win.nav.set_current(args.view, animate=False)
        win.pages.setCurrentIndex(['flow', 'graph', 'modules', 'changes'].index(args.view))
        win._fill_toolbar()
    def wanted(data=None):
        """'C10', 'C6--C9' (several) or 'C6-C9' (a range)."""
        out = []
        for token in (args.select or '').split('--'):
            token = token.strip()
            if token and data is not None:
                from model import engine
                out += engine.expand(data.raw, token) or [token]
            elif token:
                out.append(token)
        return out
    if args.select:
        win.state['sel'] = wanted()
    win.show()
    if args.shot:
        def shoot():
            if win.data is None:
                QTimer.singleShot(200, shoot)
                return
            if args.select:
                win.select(wanted(win.data), reveal=args.view != 'graph')
            if args.trace:
                win.set_trace(args.trace)
            if args.view == 'graph':
                win.graph.fit(instant=True)
            QTimer.singleShot(900, lambda: (win.grab().save(args.shot), app.quit()))
        QTimer.singleShot(300, shoot)
    sys.exit(app.exec())


if __name__ == '__main__':
    main()
