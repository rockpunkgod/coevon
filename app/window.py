"""Main window and controller: navigation, command bar, pages, properties pane, status bar, live reload."""
import os
from pathlib import Path

from PyQt6.QtCore import QEvent, QFileSystemWatcher, QPoint, QPropertyAnimation, QRectF, QSize, Qt, QThread, QTimer, QVariantAnimation, pyqtSignal
from PyQt6.QtGui import QAction, QColor, QGuiApplication, QKeySequence, QPainter, QPainterPath, QPalette, QPen, QShortcut
from PyQt6.QtWidgets import (QApplication, QDialog, QFileDialog, QFrame, QGraphicsOpacityEffect, QGridLayout, QHBoxLayout, QLabel,
                             QLineEdit, QMainWindow, QMenu, QPushButton, QScrollArea, QSizePolicy, QSlider, QSplitter, QStackedWidget,
                             QStatusBar, QToolBar, QToolButton, QVBoxLayout, QWidget)

import fluent
from board import BoardView
from fluent import FAST, PAGE, SLOW, InfoBar, apply_window_material, clear_icon_cache, css, curve, display_font, icon, motion_enabled, theme, ui_font
from graph import GraphView
from model import GOALS, LoadError, load_map, load_state, recent_maps, remember_map, save_state
from panels import ChangesView, DetailsPane, ModulesView

VIEWS = [('flow', '流程', 'flow', 'Ctrl+1'), ('graph', '全图', 'graph', 'Ctrl+2'), ('modules', '接口', 'plug', 'Ctrl+3'), ('changes', '改动', 'changes', 'Ctrl+4')]
KEYS = [('Ctrl+F', '搜索'), ('Esc', '清除搜索、追踪和选择'), ('Ctrl+1 … 4', '流程、全图、接口、改动'), ('↑ ↓ ← →', '在步骤之间移动'),
        ('Shift+方向键 / Shift+点击', '选一段流程'), ('Ctrl+点击 / Ctrl+空格', '逐个加选'), ('Ctrl+A', '选中整段'), ('D / U', '追踪下游 / 上游'),
        ('Ctrl+C', '复制改动单'), ('Ctrl+Enter', '加入改动清单'), ('Ctrl+Shift+C', '复制整张改动清单'), ('Ctrl+I', '显示或隐藏属性窗格'),
        ('Ctrl+O', '打开另一张地图'), ('F5', '重新读取地图'), ('F6', '在导航、内容、属性窗格之间切换'), ('Shift+F10 / 菜单键', '右键菜单'),
        ('全图：拖动 / 滚轮', '平移'), ('全图：Ctrl+滚轮、+ / -、0', '缩放、适应窗口')]


class Loader(QThread):
    done = pyqtSignal(object)
    failed = pyqtSignal(str)

    def __init__(self, path):
        super().__init__()
        self.path = path

    def run(self):
        try:
            self.done.emit(load_map(self.path))
        except LoadError as error:
            self.failed.emit(str(error))
        except Exception as error:                     # keep the window alive whatever the map holds
            self.failed.emit(f'{type(error).__name__}: {error}')


class NavRail(QWidget):
    """NavigationView-style pane: items with an accent pill that slides (and stretches) between them."""
    changed = pyqtSignal(str)

    def __init__(self, ctl):
        super().__init__()
        self.ctl = ctl
        self.compact = False
        lay = QVBoxLayout(self)
        lay.setContentsMargins(4, 4, 4, 8)
        lay.setSpacing(2)
        self.toggle = self._button('menu', '', '展开或收起导航')
        self.toggle.setCheckable(False)
        self.toggle.clicked.connect(lambda: self.set_compact(not self.compact))
        lay.addWidget(self.toggle)
        self.buttons = {}
        for key, text, ic, accel in VIEWS:
            b = self._button(ic, text, f'{text}（{accel}）')
            b.clicked.connect(lambda _=False, k=key: self.changed.emit(k))
            self.buttons[key] = b
            lay.addWidget(b)
        lay.addStretch(1)
        self.keys = self._button('keys', '键盘快捷键', '键盘快捷键（F1）')
        self.keys.setCheckable(False)
        self.keys.clicked.connect(ctl.show_keys)
        lay.addWidget(self.keys)
        self.indicator = QWidget(self)
        self.indicator.setFixedSize(3, 16)
        self.indicator.setAttribute(Qt.WidgetAttribute.WA_TransparentForMouseEvents)
        self._ind_anim = QPropertyAnimation(self.indicator, b'pos', self)
        self._ind_anim.setDuration(PAGE)
        self._ind_anim.setEasingCurve(curve('p2p'))
        self._stretch = QVariantAnimation(self, duration=PAGE, startValue=0.0, endValue=1.0)
        self._stretch.valueChanged.connect(lambda v: self.indicator.setFixedHeight(int(16 + 12 * (1 - abs(2 * v - 1)))))
        self.current = None
        self.badge = 0
        self.restyle()
        self.setFixedWidth(232)

    def _button(self, ic, text, tip):
        b = QToolButton()
        b.setCheckable(True)
        b.setAutoRaise(True)
        b.setToolButtonStyle(Qt.ToolButtonStyle.ToolButtonTextBesideIcon)
        b.setText(text)
        b.setProperty('ic', ic)
        b.setToolTip(tip)
        b.setMinimumHeight(36)
        b.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Fixed)
        b.setIconSize(QSize(16, 16))
        b.setFont(ui_font(14))
        return b

    def restyle(self):
        t = theme()
        for b in [self.toggle, self.keys, *self.buttons.values()]:
            b.setIcon(icon(b.property('ic')))
            b.setStyleSheet('QToolButton { text-align: left; padding-left: 10px; border: none; border-radius: 4px; background: transparent; }'
                            f'QToolButton:hover {{ background: {css(t.subtle_hover)}; }}'
                            f'QToolButton:checked {{ background: {css(t.subtle_hover)}; }}'
                            f'QToolButton:pressed {{ background: {css(t.subtle_pressed)}; color: {css(t.text2)}; }}')
        self.indicator.setStyleSheet(f'background: {css(t.accent)}; border-radius: 1px;')
        self.set_badge(self.badge)

    def set_badge(self, n):
        self.badge = n
        b = self.buttons['changes']
        b.setText('改动' + (f'  ·  {n}' if n and not self.compact else ''))

    def set_compact(self, compact):
        self.compact = compact
        for key, text, _, _ in VIEWS:
            self.buttons[key].setToolButtonStyle(Qt.ToolButtonStyle.ToolButtonIconOnly if compact else Qt.ToolButtonStyle.ToolButtonTextBesideIcon)
        self.keys.setToolButtonStyle(Qt.ToolButtonStyle.ToolButtonIconOnly if compact else Qt.ToolButtonStyle.ToolButtonTextBesideIcon)
        target = 52 if compact else 232
        if motion_enabled():
            anim = QPropertyAnimation(self, b'minimumWidth', self)
            anim2 = QPropertyAnimation(self, b'maximumWidth', self)
            for a in (anim, anim2):
                a.setDuration(SLOW)
                a.setEasingCurve(curve())
                a.setStartValue(self.width())
                a.setEndValue(target)
                a.start()
            anim2.finished.connect(lambda: self.move_indicator(self.current, animate=False))
        else:
            self.setFixedWidth(target)
        self.set_badge(self.badge)
        self.ctl.state['nav_compact'] = compact
        self.ctl.save_state_later()

    def set_current(self, key, animate=True):
        for k, b in self.buttons.items():
            b.setChecked(k == key)
        first = self.current is None
        self.current = key
        QTimer.singleShot(0, lambda: self.move_indicator(key, animate and not first))

    def move_indicator(self, key, animate=True):
        if not key:
            return
        b = self.buttons[key]
        target = QPoint(4, b.y() + (b.height() - 16) // 2)
        self.indicator.raise_()
        self.indicator.show()
        if animate and motion_enabled() and self.indicator.pos() != target:
            self._ind_anim.stop()
            self._ind_anim.setStartValue(self.indicator.pos())
            self._ind_anim.setEndValue(target)
            self._ind_anim.start()
            self._stretch.stop()
            self._stretch.start()
        else:
            self.indicator.move(target)

    def resizeEvent(self, e):
        super().resizeEvent(e)
        self.move_indicator(self.current, animate=False)


class Layer(QWidget):
    """The content layer on top of Mica: translucent fill with a rounded top-left corner, like WinUI's NavigationView content."""

    def paintEvent(self, e):
        t = theme()
        p = QPainter(self)
        p.setRenderHint(QPainter.RenderHint.Antialiasing)
        r = QRectF(self.rect()).adjusted(0.5, 0.5, 8, 8)
        path = QPainterPath()
        path.addRoundedRect(r, 8, 8)
        p.fillPath(path, t.layer if self.window().property('mica') else t.layer_solid)
        p.setPen(QPen(t.card_stroke, 1))
        p.drawPath(path)
        p.end()


class MainWindow(QMainWindow):
    def __init__(self, map_path=None):
        super().__init__()
        self.map_path = Path(map_path).resolve() if map_path else None
        self.data = None
        self.sel, self.sel_set, self.anchor, self.focus = [], set(), None, None
        self.trace_dir, self.traced, self.matches, self.just_selected = None, {}, None, set()
        self.state = load_state(self.map_path) if self.map_path else {}
        self.view = self.state.get('view', 'flow')
        self._loader = None
        self._first_load = True
        self.setWindowTitle('架构地图')
        self.resize(1440, 900)
        self.setMinimumSize(720, 480)
        self._build()
        self._shortcuts()
        self.watcher = QFileSystemWatcher(self)
        self.watcher.fileChanged.connect(self._file_changed)
        self.watcher.directoryChanged.connect(self._file_changed)
        self._reload_timer = QTimer(self, singleShot=True, interval=350, timeout=lambda: self.reload(external=True))
        self._save_timer = QTimer(self, singleShot=True, interval=600, timeout=self.save_state)
        self._search_timer = QTimer(self, singleShot=True, interval=140, timeout=self._run_search)
        QGuiApplication.styleHints().colorSchemeChanged.connect(self._theme_changed)
        if not self.map_path:
            recent = recent_maps()
            if recent:
                self.map_path = Path(recent[0])
                self.state = load_state(self.map_path)
        if self.map_path:
            self.reload()
        else:
            QTimer.singleShot(0, self.open_dialog)

    # ------------------------------------------------------------------ construction
    def _build(self):
        central = QWidget()
        root = QHBoxLayout(central)
        root.setContentsMargins(0, 0, 0, 0)
        root.setSpacing(0)
        self.nav = NavRail(self)
        self.nav.changed.connect(self.set_view)
        root.addWidget(self.nav)
        self.split = QSplitter(Qt.Orientation.Horizontal)
        self.split.setHandleWidth(5)
        self.split.setChildrenCollapsible(False)
        root.addWidget(self.split, 1)
        self.layer = Layer()
        content = QVBoxLayout(self.layer)
        content.setContentsMargins(0, 0, 0, 0)
        content.setSpacing(0)
        head = QHBoxLayout()
        head.setContentsMargins(24, 14, 20, 0)
        self.page_title = QLabel('流程')
        self.page_title.setFont(display_font(20))
        self.page_sub = QLabel('')
        self.page_sub.setFont(ui_font(12))
        head.addWidget(self.page_title)
        head.addSpacing(12)
        head.addWidget(self.page_sub, 1, Qt.AlignmentFlag.AlignBottom)
        self.head_layout = head
        content.addLayout(head)
        self.toolbar = QToolBar()
        self.toolbar.setMovable(False)
        self.toolbar.setIconSize(QSize(16, 16))
        self.toolbar.setToolButtonStyle(Qt.ToolButtonStyle.ToolButtonTextBesideIcon)
        self.toolbar.setContentsMargins(16, 4, 16, 4)
        content.addWidget(self.toolbar)
        self.pages = QStackedWidget()
        content.addWidget(self.pages, 1)
        # pages
        self.board_scroll = QScrollArea()
        self.board_scroll.setWidgetResizable(True)
        self.board_scroll.setFrameShape(QFrame.Shape.NoFrame)
        self.board = BoardView(self, self.board_scroll)
        self.board.overview_open = self.state.get('overview_open', True)
        self.board_scroll.setWidget(self.board)
        self.graph = GraphView(self)
        self.graph.collapsed = self.state.get('collapsed', False)
        self.graph.show_modules = self.state.get('show_modules', True)
        self.graph.all_edges = self.state.get('all_edges', False)
        self.graph.zoomChanged.connect(self._zoom_changed)
        self.modules_view = ModulesView(self)
        self.changes_view = ChangesView(self)
        for w in (self.board_scroll, self.graph, self.modules_view, self.changes_view):
            self.pages.addWidget(w)
        self.split.addWidget(self.layer)
        self.details = DetailsPane(self)
        self.details.setMinimumWidth(300)
        self.split.addWidget(self.details)
        self.split.setStretchFactor(0, 1)
        self.split.setStretchFactor(1, 0)
        sizes = self.state.get('split')
        self.split.setSizes(sizes if sizes else [1060, 380])
        self.split.splitterMoved.connect(lambda *_: (self.state.__setitem__('split', self.split.sizes()), self.save_state_later()))
        self.details.setVisible(self.state.get('details', True))
        self.info = InfoBar(self.layer)
        self.setCentralWidget(central)
        # command bar actions
        self.actions = {}

        def act(key, text, ic, slot, tip=None, checkable=False, shortcut=None):
            a = QAction(text, self)
            a.setProperty('ic', ic)
            a.setToolTip(f'{tip or text}' + (f'（{shortcut}）' if shortcut else ''))
            a.setCheckable(checkable)
            a.triggered.connect(slot)
            self.actions[key] = a
            return a
        act('down', '下游', 'down', lambda: self.set_trace('down'), '追踪下游：改这里会影响到哪', True, 'D')
        act('up', '上游', 'up', lambda: self.set_trace('up'), '追踪上游：它的数据和条件从哪来', True, 'U')
        act('clear', '清除', 'clear', self.clear_all, '清除选择、追踪和搜索', False, 'Esc')
        act('overview', '主路总览', 'overview', self._toggle_overview, '显示或收起主路总览', True)
        act('fit', '适应窗口', 'fit', lambda: self.graph.fit(), None, False, '0')
        act('zin', '放大', 'zin', lambda: self.graph.zoom_by(1.2), None, False, '+')
        act('zout', '缩小', 'zout', lambda: self.graph.zoom_by(1 / 1.2), None, False, '-')
        act('collapsed', '按段折叠', 'collapse', lambda on: self.set_graph_option('collapsed', on), '每段收成一个方框', True)
        act('show_modules', '接口模块', 'plug', lambda on: self.set_graph_option('show_modules', on), '在全图里显示接口模块', True)
        act('all_edges', '全部连线', 'edges', lambda on: self.set_graph_option('all_edges', on), '平时只在选中时显示步骤与模块之间的连线', True)
        act('copy_all', '复制整张清单', 'copy', self.copy_basket, None, False, 'Ctrl+Shift+C')
        act('clear_basket', '清空清单', 'trash', self.clear_basket)
        act('add', '加入清单', 'addlist', self.add_to_basket, '把当前选中和写好的改动放进改动清单', False, 'Ctrl+Enter')
        act('copy', '复制改动单', 'copy', self.copy_brief, '复制给 Agent', False, 'Ctrl+C')
        self.search = QLineEdit()
        self.search.setPlaceholderText('搜索步骤、接口、文件或函数')
        self.search.setClearButtonEnabled(True)
        self.search.setFixedWidth(300)
        self.search_icon = self.search.addAction(icon('search'), QLineEdit.ActionPosition.LeadingPosition)
        self.search.textChanged.connect(lambda: self._search_timer.start())
        self.search.returnPressed.connect(self._search_enter)
        self.more = QToolButton()
        self.more.setAutoRaise(True)
        self.more.setPopupMode(QToolButton.ToolButtonPopupMode.InstantPopup)
        self.more.setToolTip('更多')
        self.more_menu = QMenu(self.more)
        self.more.setMenu(self.more_menu)
        self.more_menu.aboutToShow.connect(self._fill_more)
        self.head_layout.addWidget(self.search, 0, Qt.AlignmentFlag.AlignVCenter)
        self.head_layout.addWidget(self.more, 0, Qt.AlignmentFlag.AlignVCenter)
        # status bar
        sb = QStatusBar()
        sb.setSizeGripEnabled(True)
        self.st_count, self.st_sel, self.st_trace, self.st_problems = QLabel(), QLabel(), QLabel(), QPushButton()
        self.st_problems.setFlat(True)
        self.st_problems.clicked.connect(self._show_problems)
        for w in (self.st_count, self.st_sel, self.st_trace):
            w.setFont(ui_font(12))
            sb.addWidget(w)
        sb.addWidget(self.st_problems)
        zoom = QWidget()
        zl = QHBoxLayout(zoom)
        zl.setContentsMargins(0, 0, 8, 0)
        zl.setSpacing(4)
        self.z_out, self.z_in = QToolButton(), QToolButton()
        for b, f in ((self.z_out, 1 / 1.2), (self.z_in, 1.2)):
            b.setAutoRaise(True)
            b.clicked.connect(lambda _=False, f=f: self.graph.zoom_by(f))
        self.z_slider = QSlider(Qt.Orientation.Horizontal)
        self.z_slider.setRange(15, 250)
        self.z_slider.setFixedWidth(120)
        self.z_slider.valueChanged.connect(lambda v: self.graph.zoom_to(v / 100) if abs(v - round(self.graph.k * 100)) > 1 else None)
        self.z_pct = QLabel('100%')
        self.z_pct.setFont(ui_font(12))
        self.z_pct.setMinimumWidth(40)
        for w in (self.z_out, self.z_slider, self.z_in, self.z_pct):
            zl.addWidget(w)
        self.zoom_box = zoom
        sb.addPermanentWidget(zoom)
        self.st_ver = QLabel()
        self.st_ver.setFont(ui_font(12))
        sb.addPermanentWidget(self.st_ver)
        self.setStatusBar(sb)
        self.restyle()
        self.nav.set_compact(self.state.get('nav_compact', False)) if self.state.get('nav_compact') else None
        self.nav.set_current(self.view, animate=False)
        self.pages.setCurrentIndex([v[0] for v in VIEWS].index(self.view))
        self._fill_toolbar()

    def restyle(self):
        t = theme()
        clear_icon_cache()
        for a in self.actions.values():
            a.setIcon(icon(a.property('ic')))
        self.actions['copy'].setIcon(icon('copy'))
        self.search_icon.setIcon(icon('search'))
        self.more.setIcon(icon('more'))
        self.z_out.setIcon(icon('minus'))
        self.z_in.setIcon(icon('add'))
        self.nav.restyle()
        self.info.restyle()
        self.details.restyle()
        sub = css(t.text2)
        self.page_sub.setStyleSheet(f'color: {sub};')
        for w in (self.st_count, self.st_sel, self.st_trace, self.st_ver, self.z_pct):
            w.setStyleSheet(f'color: {sub};')
        transparent = 'background: transparent;'
        self.toolbar.setStyleSheet(f'QToolBar {{ {transparent} border: none; spacing: 2px; }}'
                                   f'QToolButton {{ padding: 5px 9px; border-radius: 4px; border: none; background: transparent; }}'
                                   f'QToolButton:hover {{ background: {css(t.subtle_hover)}; }}'
                                   f'QToolButton:pressed {{ background: {css(t.subtle_pressed)}; }}'
                                   f'QToolButton:checked {{ background: {css(t.accent)}; color: {css(t.accent_text)}; }}'
                                   f'QToolButton:disabled {{ color: {css(t.text_dis)}; }}')
        for sc in (self.board_scroll, self.changes_view):
            sc.setStyleSheet('QScrollArea { background: transparent; border: none; } QScrollArea > QWidget > QWidget { background: transparent; }')
        self.statusBar().setStyleSheet(f'QStatusBar {{ {transparent} border-top: 1px solid {css(t.divider)}; }} QStatusBar::item {{ border: none; }}')
        self.split.setStyleSheet(f'QSplitter::handle {{ background: transparent; }} QSplitter::handle:hover {{ background: {css(t.accent)}; }}')
        self.layer.update()
        self.board.update()
        self.graph.update()

    def _fill_toolbar(self):
        tb, a = self.toolbar, self.actions
        tb.clear()
        for k in ('down', 'up', 'clear'):
            tb.addAction(a[k])
        tb.addSeparator()
        if self.view == 'flow':
            a['overview'].setChecked(self.board.overview_open)
            tb.addAction(a['overview'])
        elif self.view == 'graph':
            tb.addAction(a['fit'])
            tb.addSeparator()
            a['collapsed'].setChecked(self.graph.collapsed)
            a['show_modules'].setChecked(self.graph.show_modules)
            a['all_edges'].setChecked(self.graph.all_edges)
            for k in ('collapsed', 'show_modules', 'all_edges'):
                tb.addAction(a[k])
        elif self.view == 'changes':
            tb.addAction(a['copy_all'])
            tb.addAction(a['clear_basket'])
        tb.addSeparator()
        tb.addAction(a['add'])
        tb.addAction(a['copy'])
        self._update_commands()

    def _update_commands(self):
        a = self.actions
        has = bool(self.sel)
        for k in ('down', 'up', 'add', 'copy'):
            a[k].setEnabled(has)
        a['down'].setChecked(self.trace_dir == 'down')
        a['up'].setChecked(self.trace_dir == 'up')
        a['clear'].setEnabled(has or bool(self.trace_dir) or bool(self.search.text()))
        basket = self.state.get('basket', [])
        a['copy_all'].setEnabled(bool(basket))
        a['clear_basket'].setEnabled(bool(basket))
        a['copy_all'].setText(f'复制整张清单（{len(basket)}）')
        self.zoom_box.setVisible(self.view == 'graph')

    def _fill_more(self):
        m = self.more_menu
        m.clear()
        m.addAction(icon('folder'), '打开地图…', self.open_dialog).setShortcut(QKeySequence('Ctrl+O'))
        recent = [p for p in recent_maps() if not self.map_path or Path(p) != self.map_path]
        if recent:
            sub = m.addMenu('最近打开')
            for p in recent[:10]:
                sub.addAction(p, lambda p=p: self.open_map(p))
        m.addAction(icon('refresh'), '重新读取', lambda: self.reload()).setShortcut(QKeySequence('F5'))
        if self.map_path:
            m.addAction(icon('folder'), '在资源管理器中显示', lambda: os.startfile(str(self.map_path.parent)) if hasattr(os, 'startfile') else None)
        m.addSeparator()
        m.addAction(icon('keys'), '键盘快捷键', self.show_keys).setShortcut(QKeySequence('F1'))

    def _shortcuts(self):
        def sc(seq, fn):
            s = QShortcut(QKeySequence(seq), self)
            s.activated.connect(fn)
            return s
        sc('Ctrl+F', lambda: (self.search.setFocus(), self.search.selectAll()))
        for i, (key, *_rest) in enumerate(VIEWS):
            sc(f'Ctrl+{i + 1}', lambda k=key: self.set_view(k))
        sc('Ctrl+I', lambda: self.set_details_visible(not self.details.isVisible()))
        sc('Ctrl+Return', self.add_to_basket)
        sc('Ctrl+Enter', self.add_to_basket)
        sc('Ctrl+Shift+C', self.copy_basket)
        sc('Ctrl+O', self.open_dialog)
        sc('F5', lambda: self.reload())
        sc('F1', self.show_keys)
        sc('F6', lambda: self._cycle_panes(1))
        sc('Shift+F6', lambda: self._cycle_panes(-1))
        sc('Escape', self._escape)
        sc('D', lambda: self.set_trace('down') if self.sel else None)
        sc('U', lambda: self.set_trace('up') if self.sel else None)

    def keyPressEvent(self, e):
        if e.matches(QKeySequence.StandardKey.Copy) and self.sel:
            self.copy_brief()
            return
        super().keyPressEvent(e)

    # ------------------------------------------------------------------ loading
    def open_dialog(self):
        start = str(self.map_path.parent.parent) if self.map_path else str(Path.home())
        path, _ = QFileDialog.getOpenFileName(self, '打开架构地图', start, '架构地图 (arch-map.json);;JSON (*.json)')
        if path:
            self.open_map(path)

    def open_map(self, path):
        p = Path(path)
        if p.is_dir():
            p = p / 'docs' / 'arch-map.json'
        self.save_state()
        self.map_path = p.resolve()
        self.state = load_state(self.map_path)
        self.sel, self.sel_set, self.trace_dir, self.traced = [], set(), None, {}
        self._first_load = True
        self.reload()

    def reload(self, external=False):
        if not self.map_path:
            return
        if self._loader and self._loader.isRunning():
            self._reload_timer.start()
            return
        self.statusBar().showMessage('正在读取地图…')
        self._loader = Loader(self.map_path)
        self._loader.done.connect(lambda d: self._apply(d, external))
        self._loader.failed.connect(self._failed)
        self._loader.start()

    def _failed(self, msg):
        self.statusBar().clearMessage()
        self.info.show_message(msg, 8000)

    def _apply(self, d, external):
        self.statusBar().clearMessage()
        first = self._first_load
        self._first_load = False
        self.data = d
        remember_map(self.map_path)
        for p in self.watcher.files() + self.watcher.directories():
            self.watcher.removePath(p)
        self.watcher.addPath(str(self.map_path))
        self.watcher.addPath(str(self.map_path.parent))
        self.setWindowTitle(f'{d.project} — 架构地图')
        keep = [i for i in (self.sel if not first else self.state.get('sel', [])) if d.item(i)]
        if first and not keep:
            start = d.start if d.start and d.item(d.start) else (d.main_nodes[0]['id'] if d.main_nodes else d.nodes[0]['id'] if d.nodes else None)
            keep = [start] if start else []
        self.board.set_data(d)
        self.graph.set_data(d, keep_view=not first)
        self.modules_view.set_data(d)
        self.changes_view.rebuild()
        self.sel = d.sort_ids(keep)
        self.sel_set = set(self.sel)
        self.anchor = self.sel[0] if self.sel else None
        self._recompute_trace()
        self._refresh(rebuild_details=True)
        self._run_search()
        self._update_header()
        self.st_ver.setText(f'代码 {d.version}' if d.version else '')
        if d.problems:
            self.st_problems.setText(f'⚠ {len(d.problems)} 处和代码对不上')
            self.st_problems.setToolTip('\n'.join(d.problems[:15]))
            self.st_problems.show()
        else:
            self.st_problems.hide()
        if external:
            self.info.show_message('地图已更新：Agent 刚刚 build 或 record 了改动。', 3200)

    def _file_changed(self, *_):
        if self.map_path and self.map_path.exists():
            self._reload_timer.start()

    # ------------------------------------------------------------------ views
    def set_view(self, key):
        if key == self.view and self.pages.currentIndex() == [v[0] for v in VIEWS].index(key):
            return
        self.view = key
        self.state['view'] = key
        self.nav.set_current(key)
        idx = [v[0] for v in VIEWS].index(key)
        self.pages.setCurrentIndex(idx)
        page = self.pages.currentWidget()
        if motion_enabled():
            effect = QGraphicsOpacityEffect(page)
            page.setGraphicsEffect(effect)
            fade = QPropertyAnimation(effect, b'opacity', page)
            fade.setDuration(PAGE)
            fade.setStartValue(0.0)
            fade.setEndValue(1.0)
            fade.setEasingCurve(curve())
            fade.finished.connect(lambda: page.setGraphicsEffect(None))
            fade.start()
            slide = QPropertyAnimation(page, b'pos', page)
            end = page.pos()
            slide.setDuration(PAGE)
            slide.setStartValue(end + QPoint(0, 28))
            slide.setEndValue(end)
            slide.setEasingCurve(curve())
            slide.start()
        if key == 'changes':
            self.changes_view.rebuild()
        if key == 'graph' and not self.graph._fitted and self.data:
            QTimer.singleShot(0, lambda: self.graph.fit(instant=True))
        self._update_header()
        self._fill_toolbar()
        self.save_state_later()

    def _update_header(self):
        d = self.data
        title = dict((k, t) for k, t, _, _ in VIEWS)[self.view]
        self.page_title.setText(title)
        if not d:
            self.page_sub.setText('')
            return
        subs = {'flow': f'{d.project} · {len(d.stages)} 段 · {len(d.nodes)} 步，按执行顺序排列',
                'graph': '段、步骤和接口模块之间的所有关系；拖动平移，Ctrl+滚轮缩放',
                'modules': f'{len(d.modules)} 个接口模块' if d.modules else '还没有导入接口模块',
                'changes': f'改动清单 {len(self.state.get("basket", []))} 条 · 最近改动 {len(d.history)} 次'}
        self.page_sub.setText(subs[self.view])

    def _toggle_overview(self, on):
        self.board.overview_open = on
        self.state['overview_open'] = on
        self.board.relayout()
        self.save_state_later()

    def set_graph_option(self, name, value):
        setattr(self.graph, name, value)
        self.state[name] = value
        if name in ('collapsed', 'show_modules'):
            self.graph.relayout()
            self.graph.fit()
        self.graph.update()
        self._fill_toolbar()
        self.save_state_later()

    def _zoom_changed(self, k):
        self.z_pct.setText(f'{round(k * 100)}%')
        self.z_slider.blockSignals(True)
        self.z_slider.setValue(round(k * 100))
        self.z_slider.blockSignals(False)

    def set_details_visible(self, on):
        self.details.setVisible(on)
        self.state['details'] = on
        if on:
            fluent.fade_in(self.details, SLOW)
        self.save_state_later()

    def show_details(self):
        if not self.details.isVisible():
            self.set_details_visible(True)

    def _cycle_panes(self, step):
        zones = [self.nav.buttons[self.view], self.pages.currentWidget() if self.view != 'flow' else self.board, self.details if self.details.isVisible() else None]
        zones = [z for z in zones if z]
        cur = next((i for i, z in enumerate(zones) if z.isAncestorOf(QApplication.focusWidget()) or z is QApplication.focusWidget()), -1)
        nxt = zones[(cur + step) % len(zones)]
        if nxt is self.details:
            w = self.details.scroll.widget()
            target = w.findChild(QPushButton) if w else None
            (target or self.details.close_btn).setFocus()
        else:
            nxt.setFocus()

    def _escape(self):
        if self.search.hasFocus() and self.search.text():
            self.search.clear()
            return
        self.clear_all()

    # ------------------------------------------------------------------ selection and tracing
    @property
    def dim_others(self):
        return bool(self.traced) or self.matches is not None

    def click_item(self, i, mods):
        d = self.data
        if not d or not d.item(i):
            return
        shift = bool(mods & Qt.KeyboardModifier.ShiftModifier)
        ctrl = bool(mods & Qt.KeyboardModifier.ControlModifier)
        if shift and self.anchor and d.line_of(self.anchor) == d.line_of(i):
            line = d.line_of(i)
            a, b = sorted((line.index(self.anchor), line.index(i)))
            self.select(line[a:b + 1], keep_anchor=True, focus=i)
        elif ctrl:
            self.toggle(i)
        else:
            self.select([i], focus=i)

    def toggle(self, i):
        ids = [x for x in self.sel if x != i] if i in self.sel_set else self.sel + [i]
        self.select(ids, focus=i)
        self.anchor = i

    def select(self, ids, keep_anchor=False, focus=None, reveal=False, source=None):
        d = self.data
        if not d:
            return
        before = set(self.sel)
        self.sel = d.sort_ids(ids)
        self.sel_set = set(self.sel)
        self.just_selected = self.sel_set - before
        if not keep_anchor:
            self.anchor = self.sel[0] if self.sel else None
        if focus:
            self.board.focus_id = focus
        self._recompute_trace()
        self.board.selection_changed(self.just_selected)
        self._refresh(rebuild_details=True, source=source)
        if reveal and self.sel:
            self.reveal(self.sel[0])
        self.state['sel'] = self.sel
        self.save_state_later()

    def reveal(self, i):
        d = self.data
        if self.view == 'graph':
            self.graph.reveal(i)
        elif d.is_mod(i):
            if self.view != 'modules':
                self.set_view('modules')
            self.modules_view.reveal(i)
        else:
            if self.view != 'flow':
                self.set_view('flow')
            self.board.ensure_visible(i)

    def set_trace(self, direction):
        self.trace_dir = None if self.trace_dir == direction else direction
        self._recompute_trace()
        self._refresh(rebuild_details=True)

    def _recompute_trace(self):
        self.traced = self.data.reach(self.sel, self.trace_dir) if self.data and self.trace_dir and self.sel else {}

    def clear_all(self):
        if self.search.text():
            self.search.clear()
        self.trace_dir = None
        self.select([])

    def _refresh(self, rebuild_details=False, source=None):
        self.board.update()
        self.graph.update()
        if source != 'modules':
            self.modules_view.sync(self.sel_set)
        if rebuild_details:
            self.details.rebuild()
        self._update_commands()
        d = self.data
        if d:
            self.st_count.setText(f'{len(d.stages)} 段 · {len(d.nodes)} 步 · {len(d.modules)} 个接口')
            self.st_sel.setText(f'已选 {d.label(self.sel)}（{len(self.sel)} 项）' if self.sel else '未选择')
            self.st_trace.setText(f'{"下游" if self.trace_dir == "down" else "上游"} {len(self.traced)} 处' if self.trace_dir else '未追踪')

    def _run_search(self):
        d = self.data
        q = self.search.text().strip().lower()
        if not d or not q:
            self.matches = None
        else:
            terms = q.split()

            def hay(x, stage=''):
                return ' '.join([x.get('id', ''), x.get('title', '') or x.get('name', ''), x.get('what', ''), x.get('state', ''), x.get('timing', ''),
                                 x.get('records', ''), ' '.join(x.get('settings', [])), ' '.join(x.get('code', [])), x.get('kind', ''),
                                 x.get('group', ''), ' '.join(x.get('match', [])), stage, str(x.get('config', ''))]).lower()
            found = {n['id'] for n in d.nodes if all(tm in hay(n, d.stage_of[n['id']]['name']) for tm in terms)}
            found |= {m['id'] for m in d.modules if all(tm in hay(m) for tm in terms)}
            self.matches = found
            self.statusBar().showMessage(f'搜索到 {len(found)} 处', 2500)
        self._refresh()

    def _search_enter(self):
        if self.matches:
            first = min(self.matches, key=lambda i: self.data.rank.get(i, 10 ** 6))
            self.select([first], reveal=True)

    # ------------------------------------------------------------------ menus and dialogs
    def open_menu(self, i, global_pos):
        d = self.data
        m = QMenu(self)
        m.addAction(icon('down'), '追踪下游', lambda: self.set_trace('down') if self.trace_dir != 'down' else None).setShortcut(QKeySequence('D'))
        m.addAction(icon('up'), '追踪上游', lambda: self.set_trace('up') if self.trace_dir != 'up' else None).setShortcut(QKeySequence('U'))
        m.addSeparator()
        m.addAction(icon('copy'), '复制改动单', self.copy_brief).setShortcut(QKeySequence('Ctrl+C'))
        m.addAction(icon('addlist'), '加入改动清单', self.add_to_basket).setShortcut(QKeySequence('Ctrl+Return'))
        m.addAction(icon('copy'), '复制编号', lambda: self.copy(d.label(self.sel), f'已复制：{d.label(self.sel)}'))
        anchors = '\n'.join(d.full_path(a.partition(':')[0].strip()) + ('  ' + a.partition(':')[2].strip() if a.partition(':')[2].strip() else '')
                            for a in (d.item(i) or {}).get('code', []))
        m.addAction(icon('copy'), '复制代码位置', lambda: self.copy(anchors, '已复制代码位置'))
        m.addSeparator()
        if d.is_step(i):
            m.addAction(icon('flow'), '在流程中显示', lambda: (self.set_view('flow'), self.board.ensure_visible(i)))
        else:
            m.addAction(icon('plug'), '在接口中显示', lambda: (self.set_view('modules'), self.modules_view.reveal(i)))
        m.addAction(icon('graph'), '在全图中显示', lambda: (self.set_view('graph'), QTimer.singleShot(PAGE, lambda: self.graph.reveal(i))))
        if d.is_step(i):
            m.addAction(icon('stage'), '选中整段', lambda: self.select([n['id'] for n in d.stage_of[i]['nodes']])).setShortcut(QKeySequence('Ctrl+A'))
        m.exec(global_pos)

    def show_keys(self):
        dlg = QDialog(self)
        dlg.setWindowTitle('键盘快捷键')
        lay = QVBoxLayout(dlg)
        lay.setContentsMargins(24, 20, 24, 16)
        title = QLabel('键盘快捷键')
        title.setFont(display_font(20))
        lay.addWidget(title)
        grid = QGridLayout()
        grid.setHorizontalSpacing(18)
        grid.setVerticalSpacing(6)
        for r, (k, v) in enumerate(KEYS):
            kl = QLabel(k)
            kl.setFont(fluent.mono_font(12))
            grid.addWidget(kl, r, 0)
            grid.addWidget(QLabel(v), r, 1)
        lay.addLayout(grid)
        ok = QPushButton('关闭')
        ok.setDefault(True)
        ok.clicked.connect(dlg.accept)
        row = QHBoxLayout()
        row.addStretch(1)
        row.addWidget(ok)
        lay.addLayout(row)
        fluent.fade_in(dlg, SLOW)
        dlg.exec()

    def _show_problems(self):
        if not self.data or not self.data.problems:
            return
        self.info.show_message('地图和代码对不上：' + '；'.join(self.data.problems[:4]) + (' 等' if len(self.data.problems) > 4 else '') +
                               '。让 Agent 运行 archmap check 修好。', 9000)

    # ------------------------------------------------------------------ change notes and the change list
    def copy(self, text, msg):
        QApplication.clipboard().setText(text)
        self.info.show_message(msg)

    def copy_brief(self):
        if not self.sel or not self.data:
            return
        st = self.state
        self.copy(self.data.brief(self.sel, st.get('action', 'optimize'), st.get('goals', []), st.get('note', '')), '已复制改动单，粘贴给 Agent 即可。')

    def add_to_basket(self):
        if not self.sel:
            return
        st = self.state
        st.setdefault('basket', []).append(dict(ids=list(self.sel), action=st.get('action', 'optimize'), goals=list(st.get('goals', [])), note=st.get('note', '')))
        st['note'] = ''
        self.details.clear_note()
        self.details.update_preview()
        self.save_state()
        self.basket_changed()
        self.info.show_message(f'已加入改动清单（共 {len(st["basket"])} 条）。到“改动”里一次复制。')

    def copy_basket(self):
        basket = self.state.get('basket', [])
        if basket and self.data:
            self.copy(self.data.basket_text(basket), f'已复制整张改动清单（{len(basket)} 条）。')

    def clear_basket(self):
        self.state['basket'] = []
        self.save_state()
        self.basket_changed()

    def basket_changed(self):
        self.nav.set_badge(len(self.state.get('basket', [])))
        if self.view == 'changes':
            self.changes_view.rebuild()
        self._update_commands()
        self._update_header()

    # ------------------------------------------------------------------ state, theme, window
    def save_state(self):
        if self.map_path:
            self.state['view'] = self.view
            save_state(self.map_path, self.state)

    def save_state_later(self):
        self._save_timer.start()

    def _theme_changed(self, *_):
        theme().refresh()
        fluent.clear_icon_cache()
        apply_window_material(self)
        self.restyle()
        self.modules_view.set_data(self.data)
        self.changes_view.rebuild()

    def showEvent(self, e):
        super().showEvent(e)
        if not getattr(self, '_material', False):
            self._material = True
            self.setProperty('mica', bool(self.property('mica_requested')) and apply_window_material(self))
            self.layer.update()
        self.nav.set_badge(len(self.state.get('basket', [])))

    def resizeEvent(self, e):
        super().resizeEvent(e)
        self.info.reposition()

    def closeEvent(self, e):
        self.state['split'] = self.split.sizes()
        self.save_state()
        super().closeEvent(e)
