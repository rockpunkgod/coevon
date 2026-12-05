"""Properties pane, 接口 view and 改动 view, built from native Qt widgets in the Windows 11 style."""
from PyQt6.QtCore import QPoint, QRect, QSize, Qt
from PyQt6.QtGui import QFont, QFontMetrics
from PyQt6.QtWidgets import (QAbstractItemView, QComboBox, QFrame, QGridLayout, QHBoxLayout, QHeaderView, QLabel, QLayout,
                             QListWidget, QListWidgetItem, QPlainTextEdit, QPushButton, QScrollArea, QSizePolicy, QSplitter,
                             QStackedWidget, QTableWidget, QTableWidgetItem, QToolButton, QTreeWidget, QTreeWidgetItem,
                             QVBoxLayout, QWidget)

from fluent import accent_button, css, display_font, fade_in, group_icon, icon, mono_font, svg_pixmap, theme, ui_font
from model import ACTIONS, GOALS


class FlowLayout(QLayout):
    """Wrapping row layout for chips and toggle buttons."""

    def __init__(self, parent=None, spacing=6):
        super().__init__(parent)
        self.items = []
        self.setSpacing(spacing)
        self.setContentsMargins(0, 0, 0, 0)

    def addItem(self, item):
        self.items.append(item)

    def count(self):
        return len(self.items)

    def itemAt(self, i):
        return self.items[i] if 0 <= i < len(self.items) else None

    def takeAt(self, i):
        return self.items.pop(i) if 0 <= i < len(self.items) else None

    def hasHeightForWidth(self):
        return True

    def heightForWidth(self, w):
        return self._do(QRect(0, 0, w, 0), True)

    def setGeometry(self, rect):
        super().setGeometry(rect)
        self._do(rect, False)

    def sizeHint(self):
        return self.minimumSize()

    def minimumSize(self):
        s = QSize()
        for it in self.items:
            s = s.expandedTo(it.minimumSize())
        return s

    def _do(self, rect, test):
        x, y, line = rect.x(), rect.y(), 0
        sp = self.spacing()
        for it in self.items:
            hint = it.sizeHint()
            if x + hint.width() > rect.right() + 1 and line > 0:
                x, y, line = rect.x(), y + line + sp, 0
            if not test:
                it.setGeometry(QRect(QPoint(x, y), hint))
            x += hint.width() + sp
            line = max(line, hint.height())
        return y + line - rect.y()


def label(text, size=None, weight=None, color=None, mono=False, wrap=False, selectable=False):
    lab = QLabel(text)
    lab.setFont(mono_font(size or 12, weight) if mono else ui_font(size, weight))
    if color is not None:
        lab.setStyleSheet(f'color: {css(color)}; background: transparent;')
    lab.setWordWrap(wrap)
    if selectable:
        lab.setTextInteractionFlags(Qt.TextInteractionFlag.TextSelectableByMouse)
    return lab


def card_frame():
    f = QFrame()
    f.setObjectName('Card')
    t = theme()
    f.setStyleSheet(f'#Card {{ background: {css(t.card)}; border: 1px solid {css(t.card_stroke)}; border-radius: 8px; }}')
    return f


def chip(text, on_click=None, tip=None):
    b = QPushButton(text)
    b.setFlat(True)
    b.setFont(ui_font(12))
    b.setCursor(Qt.CursorShape.PointingHandCursor if on_click else Qt.CursorShape.ArrowCursor)
    if tip:
        b.setToolTip(tip)
    if on_click:
        b.clicked.connect(on_click)
    else:
        b.setEnabled(True)
        b.setFocusPolicy(Qt.FocusPolicy.NoFocus)
    t = theme()
    b.setStyleSheet(f'QPushButton {{ background: {css(t.subtle_hover)}; border: none; border-radius: 11px; padding: 2px 10px; color: {css(t.text)}; }}'
                    f'QPushButton:hover {{ background: {css(t.accent_soft)}; color: {css(t.accent_fg)}; }}')
    return b


def chips(items):
    w = QWidget()
    lay = FlowLayout(w, 4)
    for text, cb, tip in items:
        lay.addWidget(chip(text, cb, tip))
    return w


# ---------------------------------------------------------------- properties pane

class DetailsPane(QWidget):
    def __init__(self, ctl):
        super().__init__()
        self.ctl = ctl
        outer = QVBoxLayout(self)
        outer.setContentsMargins(0, 0, 0, 0)
        outer.setSpacing(0)
        head = QHBoxLayout()
        head.setContentsMargins(16, 10, 8, 6)
        self.title = label('属性', 14, QFont.Weight.DemiBold)
        self.title.setFont(display_font(14))
        self.close_btn = QToolButton()
        self.close_btn.setAutoRaise(True)
        self.close_btn.setToolTip('关闭属性窗格（Ctrl+I）')
        self.close_btn.clicked.connect(lambda: ctl.set_details_visible(False))
        head.addWidget(self.title, 1)
        head.addWidget(self.close_btn)
        outer.addLayout(head)
        self.scroll = QScrollArea()
        self.scroll.setWidgetResizable(True)
        self.scroll.setFrameShape(QFrame.Shape.NoFrame)
        self.scroll.setHorizontalScrollBarPolicy(Qt.ScrollBarPolicy.ScrollBarAlwaysOff)
        outer.addWidget(self.scroll, 1)
        self.preview = None
        self._last_key = None

    def restyle(self):
        self.close_btn.setIcon(icon('close'))
        self.scroll.setStyleSheet('QScrollArea { background: transparent; } QScrollArea > QWidget > QWidget { background: transparent; }')
        self.rebuild(force=True)

    def rebuild(self, force=False):
        ctl, d, t = self.ctl, self.ctl.data, theme()
        key = (tuple(ctl.sel), ctl.trace_dir, id(d))
        animate = key[:1] != (self._last_key or (None,))[:1]
        if key == self._last_key and not force:
            self.update_preview()
            return
        self._last_key = key
        body = QWidget()
        lay = QVBoxLayout(body)
        lay.setContentsMargins(16, 4, 16, 24)
        lay.setSpacing(14)
        self.preview = None
        if not d or not ctl.sel:
            empty = QVBoxLayout()
            pic = QLabel()
            pic.setPixmap(svg_pixmap('pane', t.text3, 32))
            pic.setAlignment(Qt.AlignmentFlag.AlignCenter)
            msg = label('选一个步骤或接口模块', 14, QFont.Weight.DemiBold)
            msg.setAlignment(Qt.AlignmentFlag.AlignCenter)
            sub = label('Shift 选一段流程，Ctrl 逐个加选。\n右键可以追踪、复制和加入清单。', 12, color=t.text2, wrap=True)
            sub.setAlignment(Qt.AlignmentFlag.AlignCenter)
            empty.addSpacing(48)
            for w in (pic, msg, sub):
                empty.addWidget(w)
            lay.addLayout(empty)
            lay.addStretch(1)
            self.scroll.setWidget(body)
            return
        ids = ctl.sel
        items = [d.item(i) for i in ids]
        one = items[0] if len(items) == 1 else None
        # header
        head = QHBoxLayout()
        badge = QLabel(d.label(ids))
        badge.setFont(mono_font(13, QFont.Weight.DemiBold))
        badge.setAlignment(Qt.AlignmentFlag.AlignCenter)
        badge.setMinimumSize(40, 40)
        badge.setMaximumWidth(140)
        badge.setStyleSheet(f'background: {css(t.accent)}; color: {css(t.accent_text)}; border-radius: 8px; padding: 0 8px;')
        head.addWidget(badge, 0, Qt.AlignmentFlag.AlignTop)
        texts = QVBoxLayout()
        texts.setSpacing(2)
        if one and ids[0] in d.by_id:
            s = d.stage_of[ids[0]]
            texts.addWidget(label(one['title'], 16, QFont.Weight.DemiBold, wrap=True))
            texts.addWidget(label(f'{s["id"]} {s["name"]} · {d.lane(s.get("lane")).get("label", "")}', 12, color=t.text2))
        elif one:
            texts.addWidget(label(one['name'], 16, QFont.Weight.DemiBold, wrap=True))
            texts.addWidget(label(f'接口模块 · {one.get("group", "")} · {one.get("kind", "")}', 12, color=t.text2, wrap=True))
        else:
            texts.addWidget(label(f'选中 {len(ids)} 项', 16, QFont.Weight.DemiBold))
            where = list(dict.fromkeys(f'{d.stage_of[i]["id"]} {d.stage_of[i]["name"]}' if i in d.by_id else '接口模块' for i in ids))
            texts.addWidget(label('、'.join(where), 12, color=t.text2, wrap=True))
        head.addLayout(texts, 1)
        lay.addLayout(head)
        if one and one.get('what'):
            lay.addWidget(label(one['what'], 13, wrap=True, selectable=True))
        if not one:
            box = QVBoxLayout()
            box.setSpacing(0)
            for i in ids:
                row = QHBoxLayout()
                row.addWidget(label(i, 12, color=t.text2, mono=True))
                row.addWidget(label(d.title(i), 13), 1)
                rm = QToolButton()
                rm.setAutoRaise(True)
                rm.setIcon(icon('close'))
                rm.setToolTip('从选择中移除')
                rm.clicked.connect(lambda _=False, x=i: ctl.select([y for y in ctl.sel if y != x]))
                row.addWidget(rm)
                box.addLayout(row)
            lay.addLayout(box)
        # properties
        grid = QGridLayout()
        grid.setHorizontalSpacing(12)
        grid.setVerticalSpacing(8)
        grid.setColumnStretch(1, 1)
        row = 0

        def prop(name, widget):
            nonlocal row
            if widget is None:
                return
            k = label(name, 12, color=t.text2)
            k.setAlignment(Qt.AlignmentFlag.AlignTop | Qt.AlignmentFlag.AlignLeft)
            grid.addWidget(k, row, 0, Qt.AlignmentFlag.AlignTop)
            grid.addWidget(widget, row, 1)
            row += 1
        anchors = list(dict.fromkeys(a for x in items for a in (x.get('code') or [])))
        prop('代码', self._code(anchors))
        if one and ids[0] in d.by_id:
            n = one
            if n.get('state'):
                prop('状态', label(n['state'], 13, wrap=True, selectable=True))
            if n.get('timing'):
                prop('时序', label(n['timing'], 13, wrap=True, selectable=True))
            if n.get('settings'):
                prop('设置', chips([(s, None, None) for s in n['settings']]))
            if n.get('records'):
                prop('记录', label(n['records'], 13, wrap=True, selectable=True))
            mods = d.mlinks.get(ids[0], {})
            if mods:
                prop('接口', chips([(f'{d.title(m)} · {info["how"]}', (lambda _=False, x=m: ctl.select([x], reveal=True)),
                                     f'自动发现：{info.get("at", "")}' if info.get('auto') else '地图里写明的') for m, info in mods.items()]))
        elif one:
            m = one
            if m.get('config'):
                prop('配置', self._kv(m['config']))
            if m.get('pins'):
                prop('引脚', self._kv({p.get('pin', ''): ' · '.join(x for x in (p.get('signal'), p.get('label')) if x) for p in m['pins']}))
            if m.get('irq'):
                prop('中断', self._kv({q['name']: f'抢占 {q.get("priority", "")}' + (f' / 子 {q["sub"]}' if q.get('sub') else '') for q in m['irq']}))
            if m.get('dma'):
                prop('DMA', self._kv({x.get('request') or x.get('stream', ''): ' · '.join(str(x[k]) for k in ('stream', 'dir', 'mode', 'priority') if x.get(k)) for x in m['dma']}))
            if m.get('via'):
                prop('经由', chips([(d.title(v), (lambda _=False, x=v: ctl.select([x], reveal=True)), None) for v in m['via']]))
            users = d.users.get(ids[0], [])
            if users:
                prop('用到它', chips([(f'{u} {d.title(u)} · {info["how"]}', (lambda _=False, x=u: ctl.select([x], reveal=True)), None) for u, info in users]))
            if m.get('match'):
                prop('认它的名字', chips([(x, None, None) for x in m['match'][:16]]))
        else:
            states = list(dict.fromkeys(x.get('state') for x in items if x.get('state')))
            timing = [f'{i} {x["timing"]}' for i, x in zip(ids, items) if x.get('timing')]
            if states:
                prop('状态', label('；'.join(states), 13, wrap=True))
            if timing:
                prop('时序', label('；'.join(timing), 13, wrap=True))
        lay.addLayout(grid)
        prev, nxt = d.around(ids)
        if prev or nxt:
            nav = QHBoxLayout()
            for target, word in ((prev, '上一步' if one else '进入这段之前'), (nxt, '下一步' if one else '这段之后')):
                b = QPushButton(f'{word}\n{target["id"]} {target["title"]}' if target else f'{word}\n—')
                b.setEnabled(bool(target))
                b.setMinimumHeight(48)
                b.setFont(ui_font(12))
                if target:
                    b.clicked.connect(lambda _=False, x=target['id']: ctl.select([x], reveal=True))
                nav.addWidget(b)
            lay.addLayout(nav)
        lay.addWidget(self._reach_card(ids))
        lay.addWidget(self._composer())
        lay.addStretch(1)
        self.scroll.setWidget(body)
        if animate:
            fade_in(body, 120)

    def _code(self, anchors):
        if not anchors:
            return None
        d, t = self.ctl.data, theme()
        w = QWidget()
        lay = QVBoxLayout(w)
        lay.setContentsMargins(0, 0, 0, 0)
        lay.setSpacing(2)
        for a in anchors:
            file, _, name = a.partition(':')
            full = d.full_path(file.strip())
            text = full + (f'  {name.strip()}' if name.strip() else '')
            row = QHBoxLayout()
            col = QVBoxLayout()
            col.setSpacing(0)
            col.addWidget(label(name.strip() or file.strip().split('/')[-1], 12, QFont.Weight.DemiBold, mono=True, wrap=True, selectable=True))
            path = label('', 11, color=t.text2, mono=True)
            path.setText(QFontMetrics(mono_font(11)).elidedText(full, Qt.TextElideMode.ElideLeft, 260))
            path.setToolTip(full)
            col.addWidget(path)
            row.addLayout(col, 1)
            copy = QToolButton()
            copy.setAutoRaise(True)
            copy.setIcon(icon('copy'))
            copy.setToolTip('复制代码位置')
            copy.clicked.connect(lambda _=False, x=text: self.ctl.copy(x, f'已复制：{x}'))
            row.addWidget(copy, 0, Qt.AlignmentFlag.AlignTop)
            lay.addLayout(row)
        return w

    def _kv(self, mapping):
        t = theme()
        w = QWidget()
        g = QGridLayout(w)
        g.setContentsMargins(0, 0, 0, 0)
        g.setHorizontalSpacing(10)
        g.setVerticalSpacing(2)
        g.setColumnStretch(1, 1)
        for r, (k, v) in enumerate(list(mapping.items())[:48]):
            g.addWidget(label(str(k), 12, color=t.text2, wrap=True), r, 0, Qt.AlignmentFlag.AlignTop)
            g.addWidget(label(str(v), 12, mono=True, wrap=True, selectable=True), r, 1)
        return w

    def _reach_card(self, ids):
        ctl, d, t = self.ctl, self.ctl.data, theme()
        card = card_frame()
        lay = QVBoxLayout(card)
        lay.setContentsMargins(16, 12, 16, 12)
        lay.setSpacing(8)
        top = QHBoxLayout()
        top.addWidget(label('影响范围', 14, QFont.Weight.DemiBold))
        top.addWidget(label('沿数据和控制流追踪', 12, color=t.text2), 1)
        lay.addLayout(top)
        down, up = d.reach(ids, 'down'), d.reach(ids, 'up')
        row = QHBoxLayout()
        for direction, n, ic, key in (('down', len(down), 'down', 'D'), ('up', len(up), 'up', 'U')):
            b = QPushButton(f'{"下游" if direction == "down" else "上游"} {n} 处')
            b.setIcon(icon(ic))
            b.setCheckable(True)
            b.setChecked(ctl.trace_dir == direction)
            b.setToolTip(f'{"改这里会影响到哪" if direction == "down" else "它的数据和条件从哪来"}（{key}）')
            b.clicked.connect(lambda _=False, x=direction: ctl.set_trace(x))
            row.addWidget(b)
        row.addStretch(1)
        lay.addLayout(row)
        if ctl.trace_dir:
            reach = down if ctl.trace_dir == 'down' else up
            lst = QListWidget()
            lst.setFrameShape(QFrame.Shape.NoFrame)
            lst.setStyleSheet('QListWidget { background: transparent; }')
            for i, hops in sorted(reach.items(), key=lambda kv: (kv[1], d.rank.get(kv[0], 10 ** 6)))[:120]:
                it = QListWidgetItem(f'{i}  {d.title(i)}    {hops} 跳')
                it.setData(Qt.ItemDataRole.UserRole, i)
                lst.addItem(it)
            lst.setFixedHeight(min(220, 26 * max(1, lst.count()) + 8))
            lst.itemActivated.connect(lambda it: ctl.select([it.data(Qt.ItemDataRole.UserRole)], reveal=True))
            lst.itemClicked.connect(lambda it: ctl.select([it.data(Qt.ItemDataRole.UserRole)], reveal=True))
            lay.addWidget(lst)
        return card

    def _composer(self):
        ctl, t = self.ctl, theme()
        st = ctl.state
        card = card_frame()
        lay = QVBoxLayout(card)
        lay.setContentsMargins(16, 14, 16, 16)
        lay.setSpacing(10)
        lay.addWidget(label('改动单', 14, QFont.Weight.DemiBold))
        lay.addWidget(label('怎么改', 12, color=t.text2))
        combo = QComboBox()
        for key, name, _ in ACTIONS:
            combo.addItem(name, key)
        combo.setCurrentIndex(max(0, [a[0] for a in ACTIONS].index(st.get('action', 'optimize')) if st.get('action', 'optimize') in [a[0] for a in ACTIONS] else 0))
        combo.currentIndexChanged.connect(lambda _: (st.__setitem__('action', combo.currentData()), self.update_preview(), ctl.save_state()))
        lay.addWidget(combo)
        lay.addWidget(label('目标（可多选）', 12, color=t.text2))
        goals_w = QWidget()
        flow = FlowLayout(goals_w, 6)
        chosen = set(st.get('goals', []))
        for g in GOALS:
            b = QPushButton(g)
            b.setCheckable(True)
            b.setChecked(g in chosen)

            def toggled(on, g=g):
                cur = set(st.get('goals', []))
                cur.add(g) if on else cur.discard(g)
                st['goals'] = [x for x in GOALS if x in cur]
                self.update_preview()
                ctl.save_state()
            b.toggled.connect(toggled)
            flow.addWidget(b)
        lay.addWidget(goals_w)
        lay.addWidget(label('说明', 12, color=t.text2))
        note = QPlainTextEdit()
        note.setPlaceholderText('现在哪里不好、要改成什么（可以留空，复制后再补）')
        note.setPlainText(st.get('note', ''))
        note.setFixedHeight(84)
        note.textChanged.connect(lambda: (st.__setitem__('note', note.toPlainText()), self.update_preview(), ctl.save_state_later()))
        self.note = note
        lay.addWidget(note)
        buttons = QHBoxLayout()
        copy = accent_button(QPushButton('复制改动单'))
        copy.setIcon(icon('copy', t.accent_text))
        copy.setAutoDefault(False)
        copy.setToolTip('复制给 Agent（Ctrl+C）')
        copy.clicked.connect(ctl.copy_brief)
        add = QPushButton('加入清单')
        add.setIcon(icon('addlist'))
        add.setToolTip('攒几条再一起交（Ctrl+Enter）')
        add.clicked.connect(ctl.add_to_basket)
        buttons.addWidget(copy)
        buttons.addWidget(add)
        buttons.addStretch(1)
        lay.addLayout(buttons)
        toggle = QToolButton()
        toggle.setText('预览')
        toggle.setCheckable(True)
        toggle.setAutoRaise(True)
        toggle.setToolButtonStyle(Qt.ToolButtonStyle.ToolButtonTextBesideIcon)
        toggle.setIcon(icon('chevron-right'))
        self.preview = QPlainTextEdit()
        self.preview.setReadOnly(True)
        self.preview.setFont(mono_font(12))
        self.preview.setFixedHeight(240)
        self.preview.setVisible(bool(st.get('preview_open')))
        toggle.setChecked(bool(st.get('preview_open')))
        toggle.setIcon(icon('chevron' if st.get('preview_open') else 'chevron-right'))

        def show_preview(on):
            st['preview_open'] = on
            toggle.setIcon(icon('chevron' if on else 'chevron-right'))
            self.preview.setVisible(on)
            if on:
                fade_in(self.preview, 167)
        toggle.toggled.connect(show_preview)
        lay.addWidget(toggle)
        lay.addWidget(self.preview)
        self.update_preview()
        return card

    def update_preview(self):
        if self.preview is not None and self.ctl.data:
            st = self.ctl.state
            self.preview.setPlainText(self.ctl.data.brief(self.ctl.sel, st.get('action', 'optimize'), st.get('goals', []), st.get('note', '')))

    def clear_note(self):
        if getattr(self, 'note', None) is not None:
            try:
                self.note.blockSignals(True)
                self.note.clear()
                self.note.blockSignals(False)
            except RuntimeError:
                pass


# ---------------------------------------------------------------- 接口 view

class ModulesView(QWidget):
    def __init__(self, ctl):
        super().__init__()
        self.ctl = ctl
        self._sync = False
        lay = QVBoxLayout(self)
        lay.setContentsMargins(24, 4, 20, 16)
        self.stack = QStackedWidget()
        lay.addWidget(self.stack)
        self.empty = QLabel()
        self.empty.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self.empty.setWordWrap(True)
        self.split = QSplitter(Qt.Orientation.Vertical)
        self.tree = QTreeWidget()
        self.tree.setColumnCount(6)
        self.tree.setHeaderLabels(['接口模块', '类型', '引脚', '中断', 'DMA', '用在'])
        self.tree.setSelectionMode(QAbstractItemView.SelectionMode.ExtendedSelection)
        self.tree.setUniformRowHeights(True)
        self.tree.setAlternatingRowColors(False)
        self.tree.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        self.tree.customContextMenuRequested.connect(self._menu)
        self.tree.itemSelectionChanged.connect(self._picked)
        self.tree.itemDoubleClicked.connect(lambda *_: ctl.show_details())
        self.pins = QTableWidget()
        self.pins.setColumnCount(5)
        self.pins.setHorizontalHeaderLabels(['引脚', '信号', '标签', '模块', '模式'])
        self.pins.verticalHeader().setVisible(False)
        self.pins.setSelectionBehavior(QAbstractItemView.SelectionBehavior.SelectRows)
        self.pins.setEditTriggers(QAbstractItemView.EditTrigger.NoEditTriggers)
        self.pins.setSortingEnabled(True)
        self.pins.itemSelectionChanged.connect(self._pin_picked)
        self.pins.horizontalHeader().setStretchLastSection(True)
        self.split.addWidget(self.tree)
        self.split.addWidget(self.pins)
        self.split.setStretchFactor(0, 3)
        self.split.setStretchFactor(1, 2)
        self.stack.addWidget(self.empty)
        self.stack.addWidget(self.split)

    def set_data(self, d):
        t = theme()
        self._sync = True
        self.tree.clear()
        self.pins.setSortingEnabled(False)
        self.pins.setRowCount(0)
        if not d or not d.modules:
            self.empty.setText('还没有接口模块\n\n让 Agent 运行 archmap import <项目目录或配置文件> --merge，\n'
                               '从 CubeMX、扩展或插件清单、package.json 等导入；或按 scan 的结果手写。')
            self.empty.setStyleSheet(f'color: {css(t.text2)};')
            self.stack.setCurrentIndex(0)
            self._sync = False
            return
        self.stack.setCurrentIndex(1)
        groups = {}
        for m in d.modules:
            groups.setdefault(m.get('group') or '其他', []).append(m)
        bold = ui_font(None, QFont.Weight.DemiBold)
        for g, mods in groups.items():
            top = QTreeWidgetItem([f'{g}（{len(mods)}）'])
            top.setIcon(0, icon(group_icon(g)))
            top.setFont(0, bold)
            top.setFlags(top.flags() & ~Qt.ItemFlag.ItemIsSelectable)
            self.tree.addTopLevelItem(top)
            for m in mods:
                prios = '/'.join(dict.fromkeys(str(q.get('priority', '')) for q in m.get('irq', [])))
                users = len(d.users.get(m['id'], []))
                it = QTreeWidgetItem([m['name'], m.get('kind', ''), str(len(m.get('pins', []))) if m.get('pins') else '',
                                      prios, str(len(m.get('dma', []))) if m.get('dma') else '', f'{users} 步' if users else '未连到步骤'])
                it.setData(0, Qt.ItemDataRole.UserRole, m['id'])
                it.setToolTip(0, m.get('what') or m['id'])
                if not users:
                    it.setForeground(5, t.text3)
                top.addChild(it)
            top.setExpanded(True)
        for c in range(1, 6):
            self.tree.header().setSectionResizeMode(c, QHeaderView.ResizeMode.ResizeToContents)
        self.tree.header().setSectionResizeMode(0, QHeaderView.ResizeMode.Stretch)
        rows = [(p, m) for m in d.modules for p in m.get('pins', [])]
        self.pins.setRowCount(len(rows))
        for r, (p, m) in enumerate(rows):
            for c, val in enumerate([p.get('pin', ''), p.get('signal', ''), p.get('label', ''), m['name'], p.get('mode', '')]):
                cell = QTableWidgetItem(val)
                cell.setData(Qt.ItemDataRole.UserRole, m['id'])
                if c == 0:
                    cell.setFont(mono_font(12))
                self.pins.setItem(r, c, cell)
        self.pins.setSortingEnabled(True)
        self.pins.sortByColumn(0, Qt.SortOrder.AscendingOrder)
        self.pins.setVisible(bool(rows))
        self._sync = False

    def sync(self, sel):
        self._sync = True
        for i in range(self.tree.topLevelItemCount()):
            top = self.tree.topLevelItem(i)
            for k in range(top.childCount()):
                it = top.child(k)
                it.setSelected(it.data(0, Qt.ItemDataRole.UserRole) in sel)
        self._sync = False

    def reveal(self, mid):
        for i in range(self.tree.topLevelItemCount()):
            top = self.tree.topLevelItem(i)
            for k in range(top.childCount()):
                if top.child(k).data(0, Qt.ItemDataRole.UserRole) == mid:
                    self.tree.scrollToItem(top.child(k))

    def _picked(self):
        if self._sync:
            return
        ids = [it.data(0, Qt.ItemDataRole.UserRole) for it in self.tree.selectedItems() if it.data(0, Qt.ItemDataRole.UserRole)]
        self.ctl.select(ids, source='modules')

    def _pin_picked(self):
        if self._sync:
            return
        rows = {i.row() for i in self.pins.selectedIndexes()}
        ids = list(dict.fromkeys(self.pins.item(r, 0).data(Qt.ItemDataRole.UserRole) for r in rows if self.pins.item(r, 0)))
        if ids:
            self.ctl.select(ids)

    def _menu(self, pos):
        it = self.tree.itemAt(pos)
        mid = it.data(0, Qt.ItemDataRole.UserRole) if it else None
        if mid:
            self.ctl.open_menu(mid, self.tree.viewport().mapToGlobal(pos))


# ---------------------------------------------------------------- 改动 view

class ChangesView(QScrollArea):
    def __init__(self, ctl):
        super().__init__()
        self.ctl = ctl
        self.setWidgetResizable(True)
        self.setFrameShape(QFrame.Shape.NoFrame)

    def rebuild(self):
        ctl, d, t = self.ctl, self.ctl.data, theme()
        body = QWidget()
        lay = QVBoxLayout(body)
        lay.setContentsMargins(24, 4, 20, 24)
        lay.setSpacing(10)
        title = label('改动清单', 15)
        title.setFont(display_font(15))
        lay.addWidget(title)
        basket = ctl.state.setdefault('basket', [])
        if not basket:
            lay.addWidget(label('清单是空的。在流程、全图或接口里选好位置，写下要怎么改，点“加入清单”；攒好几条后在这里一次复制给 Agent。',
                                13, color=t.text2, wrap=True))
        for k, b in enumerate(basket):
            card = card_frame()
            grid = QGridLayout(card)
            grid.setContentsMargins(16, 12, 12, 12)
            grid.setHorizontalSpacing(12)
            num = QLabel(str(k + 1))
            num.setFixedSize(24, 24)
            num.setAlignment(Qt.AlignmentFlag.AlignCenter)
            num.setFont(mono_font(12, QFont.Weight.DemiBold))
            num.setStyleSheet(f'background: {css(t.accent)}; color: {css(t.accent_text)}; border-radius: 12px;')
            grid.addWidget(num, 0, 0, Qt.AlignmentFlag.AlignTop)
            ids = [i for i in b['ids'] if d and d.item(i)]
            loc = QPushButton(f'{d.label(ids) if ids else "（已不在地图上）"}  {d.title(ids[0]) if len(ids) == 1 else ""}')
            loc.setFlat(True)
            loc.setFont(ui_font(14, QFont.Weight.DemiBold))
            loc.setStyleSheet(f'QPushButton {{ text-align: left; color: {css(t.accent_fg)}; border: none; padding: 0; background: transparent; }}')
            loc.setCursor(Qt.CursorShape.PointingHandCursor)
            loc.clicked.connect(lambda _=False, x=ids: ctl.select(x, reveal=True))
            meta = [dict((a, n) for a, n, _ in ACTIONS).get(b.get('action'), ''), ('目标：' + '、'.join(b['goals'])) if b.get('goals') else '']
            col = QVBoxLayout()
            col.setSpacing(2)
            col.addWidget(loc)
            col.addWidget(label(' · '.join(x for x in meta if x), 12, color=t.text2))
            grid.addLayout(col, 0, 1)
            acts = QHBoxLayout()
            for ic, tip, fn in (('arrowup', '上移', lambda _=False, i=k: self._move(i, -1)), ('arrowdown', '下移', lambda _=False, i=k: self._move(i, 1)),
                                ('trash', '移除这一条', lambda _=False, i=k: self._remove(i))):
                btn = QToolButton()
                btn.setAutoRaise(True)
                btn.setIcon(icon(ic))
                btn.setToolTip(tip)
                btn.clicked.connect(fn)
                acts.addWidget(btn)
            grid.addLayout(acts, 0, 2, Qt.AlignmentFlag.AlignTop)
            note = QPlainTextEdit(b.get('note', ''))
            note.setFixedHeight(60)
            note.textChanged.connect(lambda n=note, bb=b: (bb.__setitem__('note', n.toPlainText()), ctl.save_state_later()))
            grid.addWidget(note, 1, 1, 1, 2)
            lay.addWidget(card)
        if basket:
            row = QHBoxLayout()
            copy = accent_button(QPushButton(f'复制整张清单（{len(basket)} 条）'))
            copy.setIcon(icon('copy', t.accent_text))
            copy.clicked.connect(ctl.copy_basket)
            clear = QPushButton('清空')
            clear.setIcon(icon('trash'))
            clear.clicked.connect(ctl.clear_basket)
            row.addWidget(copy)
            row.addWidget(clear)
            row.addStretch(1)
            lay.addLayout(row)
        lay.addSpacing(12)
        h = label('最近改动', 15)
        h.setFont(display_font(15))
        lay.addWidget(h)
        hist = list(reversed(d.history)) if d else []
        if not hist:
            lay.addWidget(label('Agent 改完代码后运行 archmap record，这里会出现记录，地图上对应步骤标“改过”。', 13, color=t.text2, wrap=True))
        else:
            tree = QTreeWidget()
            tree.setHeaderLabels(['时间', '编号', '做了什么', '谁 · 提交'])
            tree.setRootIsDecorated(False)
            for e in hist:
                it = QTreeWidgetItem([e.get('at', ''), '、'.join(e.get('ids', [])), e.get('note', ''), ' · '.join(x for x in (e.get('by'), e.get('rev')) if x)])
                it.setData(0, Qt.ItemDataRole.UserRole, e.get('ids', []))
                it.setToolTip(2, e.get('note', ''))
                tree.addTopLevelItem(it)
            for c in (0, 1, 3):
                tree.header().setSectionResizeMode(c, QHeaderView.ResizeMode.ResizeToContents)
            tree.header().setSectionResizeMode(2, QHeaderView.ResizeMode.Stretch)
            tree.setMinimumHeight(min(360, 34 * (len(hist) + 1)))
            tree.itemActivated.connect(lambda it, _c: ctl.select(it.data(0, Qt.ItemDataRole.UserRole), reveal=True))
            tree.itemDoubleClicked.connect(lambda it, _c: ctl.select(it.data(0, Qt.ItemDataRole.UserRole), reveal=True))
            lay.addWidget(tree)
        lay.addStretch(1)
        body.setStyleSheet('background: transparent;')
        self.setWidget(body)

    def _move(self, i, dlt):
        b = self.ctl.state['basket']
        j = i + dlt
        if 0 <= j < len(b):
            b[i], b[j] = b[j], b[i]
            self.ctl.save_state()
            self.rebuild()

    def _remove(self, i):
        self.ctl.state['basket'].pop(i)
        self.ctl.save_state()
        self.ctl.basket_changed()
