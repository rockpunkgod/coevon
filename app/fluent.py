"""Windows 11 look and motion for the arch-map app: theme tokens, Fluent icons, easing curves, Mica, InfoBar."""
import ctypes
import sys

from PyQt6.QtCore import QByteArray, QEasingCurve, QPointF, QPropertyAnimation, QRectF, Qt, QTimer, pyqtProperty
from PyQt6.QtGui import QColor, QFont, QGuiApplication, QIcon, QPainter, QPalette, QPixmap
from PyQt6.QtSvg import QSvgRenderer
from PyQt6.QtWidgets import QFrame, QGraphicsOpacityEffect, QHBoxLayout, QLabel, QToolButton

# ---------------------------------------------------------------- theme

LIGHT = dict(
    mica='#f3f3f3', layer='#80ffffff', layer_solid='#f9f9f9', card='#b3ffffff', card_solid='#ffffff',
    card_stroke='#0f000000', divider='#14000000', subtle_hover='#0a000000', subtle_pressed='#06000000',
    text='#e4000000', text2='#9b000000', text3='#72000000', text_dis='#5c000000',
    down='#ca5010', up='#038387', loop='#c42b1c', success='#0f7b0f', success_soft='#dff6dd', caution='#9d5d00',
    lanes=['#0063b1', '#038387', '#8764b8', '#ca5010', '#498205', '#c239b3'], scrim='#4d000000')
DARK = dict(
    mica='#202020', layer='#4d3a3a3a', layer_solid='#272727', card='#0dffffff', card_solid='#2b2b2b',
    card_stroke='#33000000', divider='#15ffffff', subtle_hover='#0fffffff', subtle_pressed='#0bffffff',
    text='#ffffff', text2='#c8ffffff', text3='#8bffffff', text_dis='#5dffffff',
    down='#f7894a', up='#4cc2c4', loop='#ff99a4', success='#6ccb5f', success_soft='#393d1b', caution='#fce100',
    lanes=['#4cc2ff', '#4cc2c4', '#b4a0ff', '#f7894a', '#9fd89f', '#ee5fb7'], scrim='#4d000000')


class Theme:
    def __init__(self):
        self.refresh()

    def refresh(self):
        self.dark = QGuiApplication.styleHints().colorScheme() == Qt.ColorScheme.Dark
        base = DARK if self.dark else LIGHT
        for k, v in base.items():
            setattr(self, k, [QColor(c) for c in v] if isinstance(v, list) else QColor(v))
        pal = QGuiApplication.palette()
        accent = pal.color(QPalette.ColorRole.Accent)
        if not accent.isValid() or accent.alpha() == 0:
            accent = QColor('#60cdff' if self.dark else '#005fb8')
        if self.dark and accent.lightness() < 140:
            accent = accent.lighter(160)
        self.accent = accent
        self.accent_text = QColor('#000000') if self.dark else QColor('#ffffff')
        self.accent_soft = QColor(accent)
        self.accent_soft.setAlpha(36 if self.dark else 26)
        self.accent_fg = accent.lighter(130) if self.dark else accent
        self.down_soft = QColor(self.down)
        self.down_soft.setAlpha(40)
        self.up_soft = QColor(self.up)
        self.up_soft.setAlpha(40)

    def lane(self, slot):
        return self.lanes[slot % len(self.lanes)]


THEME = None


def theme():
    global THEME
    if THEME is None:
        THEME = Theme()
    return THEME


def css(color):
    return f'rgba({color.red()},{color.green()},{color.blue()},{color.alphaF():.3f})'


# ---------------------------------------------------------------- fonts

def ui_font(size=None, weight=None):
    f = QFont(QGuiApplication.font())
    f.setFamilies(['Segoe UI Variable Text', 'Segoe UI', 'Microsoft YaHei UI', 'Microsoft YaHei'])
    if size:
        f.setPixelSize(size)
    if weight:
        f.setWeight(weight)
    return f


def display_font(size, weight=QFont.Weight.DemiBold):
    f = ui_font(size, weight)
    f.setFamilies(['Segoe UI Variable Display', 'Segoe UI', 'Microsoft YaHei UI', 'Microsoft YaHei'])
    return f


def mono_font(size=12, weight=None):
    f = QFont()
    f.setFamilies(['Cascadia Mono', 'Cascadia Code', 'Consolas', 'Microsoft YaHei UI'])
    f.setPixelSize(size)
    f.setStyleHint(QFont.StyleHint.Monospace)
    if weight:
        f.setWeight(weight)
    return f


# ---------------------------------------------------------------- icons (Fluent-style outlines on a 16 px grid)

ICONS = {
    'flow': '<path d="M2.5 3.5h4v3h-4zM9.5 9.5h4v3h-4zM6.5 5h3a2 2 0 0 1 2 2v2.5"/>',
    'graph': '<circle cx="4" cy="4" r="2"/><circle cx="12" cy="4" r="2"/><circle cx="8" cy="12" r="2"/><path d="M6 4h4M5 5.7l2 4.5M11 5.7l-2 4.5"/>',
    'plug': '<path d="M6 1.5v3M10 1.5v3M4 4.5h8v2.5a4 4 0 0 1-8 0zM8 11v3.5"/>',
    'changes': '<path d="M3 4h1.5M6.5 4H13M3 8h1.5M6.5 8H13M3 12h1.5M6.5 12H10"/>',
    'menu': '<path d="M2.5 4h11M2.5 8h11M2.5 12h11"/>',
    'keys': '<rect x="1.5" y="4" width="13" height="8.5" rx="1.5"/><path d="M4 7h.5M6.5 7h.5M9 7h.5M11.5 7h.5M5 10h6"/>',
    'pane': '<rect x="1.5" y="2.5" width="13" height="11" rx="1.5"/><path d="M10 2.5v11"/>',
    'close': '<path d="M4 4l8 8M12 4l-8 8"/>',
    'down': '<path d="M8 2v8.5M4.5 7.5L8 11l3.5-3.5M3 14h10"/>',
    'up': '<path d="M8 14V5.5M4.5 8.5L8 5l3.5 3.5M3 2h10"/>',
    'clear': '<path d="M3 13h10M5.5 9.5l5-5M5.5 4.5l5 5"/>',
    'fit': '<path d="M2 6V2h4M10 2h4v4M14 10v4h-4M6 14H2v-4"/>',
    'zin': '<circle cx="7" cy="7" r="4.5"/><path d="M10.5 10.5L14 14M5 7h4M7 5v4"/>',
    'zout': '<circle cx="7" cy="7" r="4.5"/><path d="M10.5 10.5L14 14M5 7h4"/>',
    'collapse': '<rect x="2" y="2" width="12" height="12" rx="2"/><path d="M5 8h6"/>',
    'expand': '<rect x="2" y="2" width="12" height="12" rx="2"/><path d="M5 8h6M8 5v6"/>',
    'edges': '<path d="M3 12C6 12 6 4 9 4h4M3 4c3 0 3 8 6 8h4"/>',
    'copy': '<rect x="5" y="5" width="8.5" height="9" rx="1.5"/><path d="M3.5 10.5V3a1 1 0 0 1 1-1H10"/>',
    'add': '<path d="M8 3v10M3 8h10"/>',
    'minus': '<path d="M3 8h10"/>',
    'addlist': '<path d="M2.5 4h7M2.5 8h7M2.5 12h4M12 9v5M9.5 11.5h5"/>',
    'check': '<path d="M3 8.5l3 3 7-7"/>',
    'chevron': '<path d="M4 6l4 4 4-4"/>',
    'chevron-right': '<path d="M6 4l4 4-4 4"/>',
    'trash': '<path d="M3 4.5h10M6.5 4.5V3h3v1.5M4.5 4.5l.7 9h5.6l.7-9"/>',
    'arrowup': '<path d="M8 13V3M4 7l4-4 4 4"/>',
    'arrowdown': '<path d="M8 3v10M4 9l4 4 4-4"/>',
    'overview': '<rect x="1.5" y="3" width="13" height="10" rx="1.5"/><path d="M4 8h2.5l1.5-2 1.5 4 1.5-2H12"/>',
    'chip': '<rect x="4.5" y="4.5" width="7" height="7" rx="1"/><path d="M6.5 2.5v2M9.5 2.5v2M6.5 11.5v2M9.5 11.5v2M2.5 6.5h2M2.5 9.5h2M11.5 6.5h2M11.5 9.5h2"/>',
    'cloud': '<path d="M4.5 12.5a3 3 0 0 1-.3-6 4 4 0 0 1 7.6 1 2.5 2.5 0 0 1 .2 5z"/>',
    'db': '<ellipse cx="8" cy="4" rx="5" ry="2"/><path d="M3 4v8c0 1.1 2.2 2 5 2s5-.9 5-2V4M3 8c0 1.1 2.2 2 5 2s5-.9 5-2"/>',
    'puzzle': '<path d="M3 5.5h2.5a1.5 1.5 0 1 1 3 0H11v2.5a1.5 1.5 0 1 1 0 3V13H3z"/>',
    'message': '<path d="M2.5 3.5h11v7.5H7l-3 2.5V11H2.5z"/>',
    'gear': '<circle cx="8" cy="8" r="2.2"/><path d="M8 1.8v1.8M8 12.4v1.8M1.8 8h1.8M12.4 8h1.8M3.6 3.6l1.3 1.3M11.1 11.1l1.3 1.3M3.6 12.4l1.3-1.3M11.1 4.9l1.3-1.3"/>',
    'window': '<rect x="1.5" y="2.5" width="13" height="11" rx="1.5"/><path d="M1.5 5.5h13"/>',
    'terminal': '<rect x="1.5" y="2.5" width="13" height="11" rx="1.5"/><path d="M4 6l2 2-2 2M8 10.5h4"/>',
    'stage': '<rect x="2" y="2" width="12" height="12" rx="2"/><path d="M5 5.5h6M5 8h6M5 10.5h3.5"/>',
    'folder': '<path d="M1.5 4.5a1 1 0 0 1 1-1h3.5l1.5 1.5h6a1 1 0 0 1 1 1v6.5a1 1 0 0 1-1 1h-11a1 1 0 0 1-1-1z"/>',
    'refresh': '<path d="M13 8a5 5 0 1 1-1.5-3.5M13 2.5v3h-3"/>',
    'more': '<circle cx="3.5" cy="8" r=".8"/><circle cx="8" cy="8" r=".8"/><circle cx="12.5" cy="8" r=".8"/>',
    'search': '<circle cx="7" cy="7" r="4.5"/><path d="M10.5 10.5L14 14"/>',
    'warning': '<path d="M8 2l6.5 11.5h-13zM8 6.5v3M8 11.5v.2"/>',
    'info': '<circle cx="8" cy="8" r="6.5"/><path d="M8 7.5v4M8 5v.2"/>',
    'success': '<circle cx="8" cy="8" r="6.5"/><path d="M5.3 8.2l1.8 1.8 3.6-3.8"/>',
    'dot': '<circle cx="8" cy="8" r="3"/>',
}
GROUP_ICONS = [('外设|总线|GPIO|引脚|中断|DMA|硬件', 'chip'), ('外部|服务|云|模型|MCP', 'cloud'), ('数据|存储|内存', 'db'),
               ('宿主|扩展|插件|Agent', 'puzzle'), ('消息|通道|事件', 'message'), ('系统|配置|时钟|设置', 'gear'),
               ('桌面|界面|窗口', 'window'), ('进程|命令|对外|接口', 'terminal'), ('中间件|RTOS', 'stage')]
_icon_cache = {}


def group_icon(group):
    import re
    for pattern, name in GROUP_ICONS:
        if re.search(pattern, group or ''):
            return name
    return 'dot'


def svg_pixmap(name, color, size=16, ratio=2.0, stroke=1.25):
    key = (name, color.name(QColor.NameFormat.HexArgb), size, ratio, stroke)
    if key in _icon_cache:
        return _icon_cache[key]
    body = ICONS.get(name, ICONS['dot'])
    svg = (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none" stroke="{color.name()}" '
           f'stroke-opacity="{color.alphaF():.3f}" stroke-width="{stroke}" stroke-linecap="round" stroke-linejoin="round">{body}</svg>')
    renderer = QSvgRenderer(QByteArray(svg.encode()))
    pm = QPixmap(int(size * ratio), int(size * ratio))
    pm.fill(Qt.GlobalColor.transparent)
    p = QPainter(pm)
    p.setRenderHint(QPainter.RenderHint.Antialiasing)
    renderer.render(p, QRectF(0, 0, size * ratio, size * ratio))
    p.end()
    pm.setDevicePixelRatio(ratio)
    _icon_cache[key] = pm
    return pm


def icon(name, color=None):
    t = theme()
    ic = QIcon()
    ic.addPixmap(svg_pixmap(name, color or t.text), QIcon.Mode.Normal)
    ic.addPixmap(svg_pixmap(name, color or t.text), QIcon.Mode.Active)
    ic.addPixmap(svg_pixmap(name, t.text_dis), QIcon.Mode.Disabled)
    return ic


def clear_icon_cache():
    _icon_cache.clear()


def accent_button(button):
    """Windows 11 primary (accent-filled) button."""
    t = theme()
    hover = t.accent.lighter(110) if not t.dark else t.accent.darker(108)
    button.setStyleSheet(
        f'QPushButton {{ background: {css(t.accent)}; color: {css(t.accent_text)}; border: 1px solid {css(t.accent.darker(115))}; '
        f'border-radius: 4px; padding: 5px 14px; min-height: 20px; }}'
        f'QPushButton:hover {{ background: {css(hover)}; }}'
        f'QPushButton:pressed {{ background: {css(t.accent.darker(125) if not t.dark else t.accent.darker(140))}; }}'
        f'QPushButton:disabled {{ background: {css(t.text_dis)}; color: {css(t.card_solid)}; border-color: transparent; }}')
    return button


# ---------------------------------------------------------------- motion

FAST, NORMAL, SLOW, PAGE = 83, 167, 250, 300


def curve(kind='decelerate'):
    c = QEasingCurve(QEasingCurve.Type.BezierSpline)
    if kind == 'decelerate':          # Fluent "fast out, slow in": cubic-bezier(0, 0, 0, 1)
        c.addCubicBezierSegment(QPointF(0, 0), QPointF(0, 1), QPointF(1, 1))
    elif kind == 'accelerate':        # cubic-bezier(1, 0, 1, 1)
        c.addCubicBezierSegment(QPointF(1, 0), QPointF(1, 1), QPointF(1, 1))
    else:                             # point to point: cubic-bezier(0.55, 0.55, 0, 1)
        c.addCubicBezierSegment(QPointF(0.55, 0.55), QPointF(0, 1), QPointF(1, 1))
    return c


def motion_enabled():
    """Windows 'Animation effects' setting (Settings > Accessibility > Visual effects)."""
    if sys.platform != 'win32':
        return True
    value = ctypes.c_int(1)
    try:
        ctypes.windll.user32.SystemParametersInfoW(0x1042, 0, ctypes.byref(value), 0)   # SPI_GETCLIENTAREAANIMATION
    except Exception:
        return True
    return bool(value.value)


def fade_in(widget, duration=120):
    if not motion_enabled():
        return
    effect = QGraphicsOpacityEffect(widget)
    widget.setGraphicsEffect(effect)
    anim = QPropertyAnimation(effect, b'opacity', widget)
    anim.setDuration(duration)
    anim.setStartValue(0.0)
    anim.setEndValue(1.0)
    anim.setEasingCurve(curve())
    anim.finished.connect(lambda: widget.setGraphicsEffect(None))
    anim.start()


# ---------------------------------------------------------------- Mica and dark title bar

def apply_window_material(window):
    """Mica backdrop and a title bar that follows the theme (Windows 11 22H2+); silently skipped elsewhere."""
    if sys.platform != 'win32':
        return False
    try:
        hwnd = int(window.winId())
        dwm = ctypes.windll.dwmapi
        dark = ctypes.c_int(1 if theme().dark else 0)
        dwm.DwmSetWindowAttribute(hwnd, 20, ctypes.byref(dark), ctypes.sizeof(dark))          # DWMWA_USE_IMMERSIVE_DARK_MODE
        if sys.getwindowsversion().build < 22621:
            return False
        backdrop = ctypes.c_int(2)                                                            # DWMSBT_MAINWINDOW (Mica)
        ok = dwm.DwmSetWindowAttribute(hwnd, 38, ctypes.byref(backdrop), ctypes.sizeof(backdrop)) == 0
        corner = ctypes.c_int(2)                                                              # DWMWCP_ROUND
        dwm.DwmSetWindowAttribute(hwnd, 33, ctypes.byref(corner), ctypes.sizeof(corner))

        class MARGINS(ctypes.Structure):
            _fields_ = [('l', ctypes.c_int), ('r', ctypes.c_int), ('t', ctypes.c_int), ('b', ctypes.c_int)]
        dwm.DwmExtendFrameIntoClientArea(hwnd, ctypes.byref(MARGINS(-1, -1, -1, -1)))
        return ok
    except Exception:
        return False


# ---------------------------------------------------------------- InfoBar

class InfoBar(QFrame):
    """Fluent InfoBar overlay: slides in at the top of the content, fades out by itself."""

    def __init__(self, parent):
        super().__init__(parent)
        self.setObjectName('InfoBar')
        self.hide()
        lay = QHBoxLayout(self)
        lay.setContentsMargins(14, 8, 6, 8)
        lay.setSpacing(12)
        self.glyph = QLabel()
        self.text = QLabel()
        self.text.setWordWrap(True)
        self.close_btn = QToolButton()
        self.close_btn.setAutoRaise(True)
        self.close_btn.clicked.connect(self.dismiss)
        lay.addWidget(self.glyph)
        lay.addWidget(self.text, 1)
        lay.addWidget(self.close_btn)
        self.timer = QTimer(self, singleShot=True, timeout=self.dismiss)
        self._offset = 0.0
        self.effect = None
        self.restyle()

    def restyle(self):
        t = theme()
        self.setStyleSheet(f'#InfoBar {{ background: {css(t.success_soft)}; border: 1px solid {css(t.card_stroke)}; border-radius: 4px; }}'
                           f'#InfoBar QLabel {{ color: {css(t.text)}; background: transparent; }}')
        self.glyph.setPixmap(svg_pixmap('success', t.success))
        self.close_btn.setIcon(icon('close'))

    def show_message(self, text, ms=4200):
        self.text.setText(text)
        self.reposition()
        self.raise_()
        if not self.isVisible():
            self.show()
            if motion_enabled():
                self.effect = QGraphicsOpacityEffect(self)
                self.setGraphicsEffect(self.effect)
                fade = QPropertyAnimation(self.effect, b'opacity', self)
                fade.setDuration(SLOW)
                fade.setStartValue(0.0)
                fade.setEndValue(1.0)
                fade.setEasingCurve(curve())
                fade.start()
                slide = QPropertyAnimation(self, b'pos', self)
                end = self.pos()
                slide.setDuration(SLOW)
                slide.setStartValue(end + QPointF(0, 8).toPoint())
                slide.setEndValue(end)
                slide.setEasingCurve(curve())
                slide.start()
        self.timer.start(ms)

    def reposition(self):
        p = self.parentWidget()
        if p:
            width = min(640, p.width() - 48)
            self.setFixedWidth(max(240, width))
            self.adjustSize()
            self.move((p.width() - self.width()) // 2, 12)

    def dismiss(self):
        if not self.isVisible():
            return
        if not motion_enabled():
            self.hide()
            return
        effect = QGraphicsOpacityEffect(self)
        self.setGraphicsEffect(effect)
        fade = QPropertyAnimation(effect, b'opacity', self)
        fade.setDuration(FAST)
        fade.setStartValue(1.0)
        fade.setEndValue(0.0)
        fade.finished.connect(self.hide)
        fade.start()


class Animated:
    """Mixin: a float property `progress` that repaints; used for hover, selection and flash animations."""
    def _get_progress(self):
        return getattr(self, '_progress', 1.0)

    def _set_progress(self, v):
        self._progress = v
        self.update()

    progress = pyqtProperty(float, _get_progress, _set_progress)
