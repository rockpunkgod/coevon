"""流程 view: the main-path overview and the stage cards, painted in one canvas for speed."""
from PyQt6.QtCore import QPointF, QRectF, Qt, QVariantAnimation
from PyQt6.QtGui import QColor, QFont, QFontMetrics, QPainter, QPainterPath, QPen, QPolygonF
from PyQt6.QtWidgets import QSizePolicy, QWidget

from fluent import FAST, NORMAL, curve, display_font, mono_font, motion_enabled, svg_pixmap, theme, ui_font

CARD_MIN, GAP, MARGIN = 268, 12, 24
ITEM_H, GROUP_H = 46, 22


def units(s):
    return sum(2 if '⺀' <= c <= '￿' else 1 for c in s or '')


def fit(s, max_units):
    if not s or units(s) <= max_units:
        return s or ''
    out = ''
    for c in s:
        if units(out + c) > max_units - 1:
            break
        out += c
    return out + '…'


def spine(data):
    """Geometry of the main-path overview in its own coordinates: lanes as bands, stages as boxes, handoffs, loops."""
    main = [s for s in data.stages if s.get('main')]
    if not main:
        return None
    used = []
    for s in main:
        lane = data.lane(s.get('lane'))
        if lane not in used:
            used.append(lane)
    used.sort(key=lambda l: data.lanes.index(l) if l in data.lanes else 0)
    sf = data.stage_for
    cross = [l for l in data.loops if sf(l['from']) and sf(l['to']) and sf(l['from']) is not sf(l['to'])
             and sf(l['from']).get('main') and sf(l['to']).get('main')]
    label_w, col_w, box_w, box_h, band_h, gap = 130, 250, 170, 50, 112, 64
    top = 10 + (len(cross) * 16 + 10 if cross else 0)
    last = main[-1]
    pill_w = max(56, units(last['handoff']) * 7.2 + 22) if last.get('handoff') else 0
    W = label_w + 10 + len(main) * col_w + (max(0, pill_w - 26) if pill_w else 0) + 16
    band_top = lambda i: top + i * (band_h + gap)  # noqa: E731
    H = band_top(len(used) - 1) + band_h + 6
    prims, hits, pos = [], [], {}
    for i, l in enumerate(used):
        prims.append(('band', QRectF(8, band_top(i), W - 16, band_h), data.slot(l['id']), fit(l.get('label', ''), 16), fit(l.get('note', ''), 18)))
    for i, s in enumerate(main):
        li = used.index(data.lane(s.get('lane')))
        x, y = label_w + 10 + i * col_w + 20, band_top(li) + 30
        pos[s['id']] = (x, y, li)
        rect = QRectF(x, y, box_w, box_h)
        prims.append(('box', rect, data.slot(s.get('lane')), fit(f'{s["id"]} {s["name"]}', 22), fit(s.get('tag') or data.lane(s.get('lane')).get('label', ''), 24)))
        hits.append((rect, ('stage', s['id'])))
    for i in range(len(main) - 1):
        s, a, b = main[i], pos[main[i]['id']], pos[main[i + 1]['id']]
        if a[2] == b[2]:
            prims.append(('line', QPointF(a[0] + box_w, a[1] + box_h / 2), QPointF(b[0] - 2, b[1] + box_h / 2), False))
            if s.get('handoff'):
                prims.append(('text', QPointF((a[0] + box_w + b[0]) / 2, a[1] - 8), fit(s['handoff'], 16), 'mono', 'center'))
        else:
            down = b[2] > a[2]
            x1, y1 = a[0] + box_w * 0.7, a[1] + box_h if down else a[1]
            x2, y2 = b[0] + box_w * 0.3, b[1] - 2 if down else b[1] + box_h + 2
            prims.append(('line', QPointF(x1, y1), QPointF(x2, y2), False))
            mid_y = band_top(min(a[2], b[2])) + band_h + gap / 2
            mx = x1 + (x2 - x1) * (mid_y - y1) / (y2 - y1)
            if s.get('handoff'):
                prims.append(('text', QPointF(mx - 10, mid_y - 3), fit(s['handoff'], 22), 'mono', 'right'))
            if s.get('handoff_note'):
                prims.append(('text', QPointF(mx - 10, mid_y + 12), fit(s['handoff_note'], 24), 'sub', 'right'))
    if last.get('handoff'):
        x, y, _ = pos[last['id']]
        px, py = x + box_w + 24, y + box_h / 2 - 15
        prims.append(('line', QPointF(x + box_w, y + box_h / 2), QPointF(px - 2, y + box_h / 2), False))
        prims.append(('pill', QRectF(px, py, pill_w, 30), last['handoff']))
    for ex in data.exits:
        s = sf(ex['from'])
        if s and s['id'] in pos:
            x, y, _ = pos[s['id']]
            prims.append(('text', QPointF(x + 4, y + box_h + 22), '↳ ' + fit(ex.get('label', ''), 22), 'monosub', 'left'))
    for k, l in enumerate(data.loops):
        a, b = sf(l['from']), sf(l['to'])
        if not a or not b or a['id'] not in pos or b['id'] not in pos:
            continue
        ax, ay, _ = pos[a['id']]
        bx, by, _ = pos[b['id']]
        path = QPainterPath()
        if a is b:
            x1, x2 = ax + box_w * 0.62, ax + box_w * 0.9
            path.moveTo(x1, ay)
            path.cubicTo(x1, ay - 26, x2, ay - 26, x2, ay - 2)
            badge = QPointF((x1 + x2) / 2, ay - 20)
        else:
            ci = cross.index(l) if l in cross else 0
            yy = 14 + ci * 16
            x1, x2 = ax + box_w * (0.5 + 0.07 * ci), bx + box_w * (0.45 - 0.07 * ci)
            path.moveTo(x1, ay)
            path.lineTo(x1, yy)
            path.lineTo(x2, yy)
            path.lineTo(x2, by - 2)
            badge = QPointF((x1 + x2) / 2, yy)
        prims.append(('loop', path, badge, k + 1))
    return W, H, prims, hits


class BoardView(QWidget):
    def __init__(self, ctl, scroll):
        super().__init__()
        self.ctl, self.scroll = ctl, scroll
        self.data = None
        self.setMouseTracking(True)
        self.setFocusPolicy(Qt.FocusPolicy.StrongFocus)
        self.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Fixed)
        self.cards, self.items, self.hits = [], {}, []
        self.overview_open = True
        self.hover = None
        self.hover_t = 1.0
        self.focus_id = None
        self.kb = False
        self.pill_t = 1.0
        self.flash = (None, 0.0)
        self._hover_anim = QVariantAnimation(self, duration=FAST, startValue=0.0, endValue=1.0)
        self._hover_anim.valueChanged.connect(self._on_hover_t)
        self._pill_anim = QVariantAnimation(self, duration=NORMAL, startValue=0.0, endValue=1.0)
        self._pill_anim.setEasingCurve(curve())
        self._pill_anim.valueChanged.connect(self._on_pill_t)
        self._flash_anim = QVariantAnimation(self, duration=1200, startValue=1.0, endValue=0.0)
        self._flash_anim.setEasingCurve(curve())
        self._flash_anim.valueChanged.connect(lambda v: self._set_flash(v))
        self._last_width = 0
        self._spine = None

    # ------------------------------------------------------------------ data and layout
    def set_data(self, data):
        self.data = data
        self._spine = spine(data)
        self.relayout()

    def _on_hover_t(self, v):
        self.hover_t = v
        self.update()

    def _on_pill_t(self, v):
        self.pill_t = v
        self.update()

    def _set_flash(self, v):
        self.flash = (self.flash[0], v)
        self.update()

    def resizeEvent(self, e):
        if abs(e.size().width() - self._last_width) > 1:
            self.relayout()
        super().resizeEvent(e)

    def relayout(self):
        d = self.data
        self.cards, self.items, self.hits, self.blocks = [], {}, [], []
        if not d:
            return
        width = max(320, self.width())
        self._last_width = width
        y = 8
        avail = width - 2 * MARGIN
        # overview
        if self._spine:
            self.blocks.append(('ov_head', QRectF(MARGIN, y, avail, 48)))
            self.hits.append((QRectF(MARGIN, y, avail, 48), ('toggle_overview', None)))
            y += 48
            if self.overview_open:
                W, H, prims, hits = self._spine
                s = min(1.0, (avail - 32) / W)
                rect = QRectF(MARGIN + 16, y + 12, W * s, H * s)
                self.blocks.append(('ov_spine', rect, s))
                for r, payload in hits:
                    self.hits.append((QRectF(rect.x() + r.x() * s, rect.y() + r.y() * s, r.width() * s, r.height() * s), payload))
                y = rect.bottom() + 8
                legend = [(k + 1, l['from'], l['to'], l.get('label', ''), False) for k, l in enumerate(d.loops)]
                legend += [('↳', e['from'], None, f'{e.get("label", "")}' + (f'：{e["note"]}' if e.get('note') else ''), True) for e in d.exits]
                for n, a, b, text, is_exit in legend:
                    self.blocks.append(('legend', QRectF(MARGIN + 16, y, avail - 32, 22), n, a, b, text, is_exit))
                    fm = QFontMetrics(mono_font(12))
                    ax = MARGIN + 16 + 28
                    self.hits.append((QRectF(ax, y, fm.horizontalAdvance(a) + 4, 22), ('ref', a)))
                    if b:
                        bx = ax + fm.horizontalAdvance(a) + QFontMetrics(ui_font(12)).horizontalAdvance(' → ')
                        self.hits.append((QRectF(bx, y, fm.horizontalAdvance(b) + 4, 22), ('ref', b)))
                    y += 22
                if d.spine_note:
                    fm = QFontMetrics(ui_font(12))
                    r = fm.boundingRect(QRectF(0, 0, avail - 32, 1000).toRect(), Qt.TextFlag.TextWordWrap, d.spine_note)
                    self.blocks.append(('note', QRectF(MARGIN + 16, y + 4, avail - 32, r.height() + 4), d.spine_note))
                    y += r.height() + 12
                y += 8
            self.blocks.append(('ov_frame', QRectF(MARGIN, self.blocks[0][1].y(), avail, y - self.blocks[0][1].y())))
            y += 16
        # stages, grouped by system, main first then side
        cols = max(1, int((avail + GAP) // (CARD_MIN + GAP)))
        cw = (avail - (cols - 1) * GAP) / cols
        groups = [(None, d.stages)]
        if d.systems:
            known = {s['id'] for s in d.systems}
            groups = [(sys_, [s for s in d.stages if s.get('system') == sys_['id']]) for sys_ in d.systems]
            groups.append((None, [s for s in d.stages if s.get('system') not in known]))
        for sys_, stages in groups:
            if not stages:
                continue
            if sys_:
                self.blocks.append(('section', QRectF(MARGIN, y, avail, 28), sys_.get('label') or sys_['id'], sys_.get('note', '')))
                y += 32
            for part, label in ((True, None), (False, '旁路与底座')):
                chunk = [s for s in stages if bool(s.get('main')) == part]
                if not chunk:
                    continue
                if label:
                    self.blocks.append(('section', QRectF(MARGIN, y + 8, avail, 28), label, ''))
                    y += 40
                for row_start in range(0, len(chunk), cols):
                    row = chunk[row_start:row_start + cols]
                    heights = []
                    for k, s in enumerate(row):
                        x = MARGIN + k * (cw + GAP)
                        card = self._layout_card(s, QRectF(x, y, cw, 0))
                        heights.append(card['rect'].height())
                        self.cards.append(card)
                    y += max(heights) + GAP
                y += 8
        self.total_h = int(y + 24)
        self.setMinimumHeight(self.total_h)
        self.setMaximumHeight(self.total_h)
        self.update()

    def _layout_card(self, s, rect):
        x, y, w = rect.x(), rect.y(), rect.width()
        card = dict(stage=s, rows=[])
        cy = y + 58
        card['select_all'] = QRectF(x + w - 64, y + 10, 54, 22)
        self.hits.append((card['select_all'], ('stage_all', s['id'])))
        if s.get('where'):
            card['where'] = QRectF(x + 12, cy, w - 24, 18)
            cy += 20
        if s.get('states'):
            card['states'] = QRectF(x + 12, cy, w - 24, 16)
            cy += 20
        cy += 2
        for n in s['nodes']:
            if n.get('group'):
                card['rows'].append(('group', QRectF(x + 8, cy, w - 16, GROUP_H), n['group']))
                cy += GROUP_H
            r = QRectF(x + 6, cy, w - 12, ITEM_H - 2)
            card['rows'].append(('item', r, n['id']))
            self.items[n['id']] = r
            self.hits.append((r, ('item', n['id'])))
            cy += ITEM_H
        if s.get('exit'):
            card['exit'] = QRectF(x + 12, cy + 4, w - 24, 26)
            cy += 32
        card['rect'] = QRectF(x, y, w, cy - y + 8)
        return card

    # ------------------------------------------------------------------ painting
    def paintEvent(self, e):
        if not self.data:
            return
        t = theme()
        p = QPainter(self)
        p.setRenderHint(QPainter.RenderHint.Antialiasing)
        p.setRenderHint(QPainter.RenderHint.TextAntialiasing)
        clip = QRectF(e.rect())
        for b in self.blocks:
            if b[0] == 'ov_frame':
                self._card_bg(p, b[1])
        for b in self.blocks:
            kind = b[0]
            if kind == 'ov_head':
                r = b[1]
                p.drawPixmap(int(r.x() + 16), int(r.y() + 16), svg_pixmap('overview', t.text))
                p.setFont(ui_font(14, QFont.Weight.DemiBold))
                p.setPen(t.text)
                p.drawText(QRectF(r.x() + 44, r.y(), 200, r.height()), Qt.AlignmentFlag.AlignVCenter, '主路总览')
                p.setFont(ui_font(12))
                p.setPen(t.text2)
                p.drawText(QRectF(r.x() + 120, r.y(), r.width() - 170, r.height()), Qt.AlignmentFlag.AlignVCenter,
                           '每条带是一条执行线；箭头上是交接的东西；红色虚线是回路')
                p.save()
                p.translate(r.right() - 26, r.center().y())
                if not self.overview_open:
                    p.rotate(-90)
                p.drawPixmap(-8, -8, svg_pixmap('chevron', t.text2))
                p.restore()
                if self.overview_open:
                    p.setPen(QPen(t.divider, 1))
                    p.drawLine(QPointF(r.x() + 1, r.bottom()), QPointF(r.right() - 1, r.bottom()))
            elif kind == 'ov_spine' and b[1].intersects(clip):
                self._paint_spine(p, b[1], b[2])
            elif kind == 'legend':
                self._paint_legend(p, *b[1:])
            elif kind == 'note':
                p.setFont(ui_font(12))
                p.setPen(t.text2)
                p.drawText(b[1], Qt.TextFlag.TextWordWrap, b[2])
            elif kind == 'section':
                p.setFont(display_font(15))
                p.setPen(t.text)
                p.drawText(b[1], Qt.AlignmentFlag.AlignVCenter, b[2])
                if b[3]:
                    fm = QFontMetrics(display_font(15))
                    p.setFont(ui_font(12))
                    p.setPen(t.text2)
                    p.drawText(b[1].adjusted(fm.horizontalAdvance(b[2]) + 10, 0, 0, 0), Qt.AlignmentFlag.AlignVCenter, b[3])
        for card in self.cards:
            if card['rect'].intersects(clip):
                self._paint_card(p, card)
        p.end()

    def _card_bg(self, p, rect, flash=0.0):
        t = theme()
        p.setPen(QPen(t.card_stroke, 1))
        p.setBrush(t.card)
        p.drawRoundedRect(rect.adjusted(0.5, 0.5, -0.5, -0.5), 8, 8)
        if flash > 0:
            c = QColor(t.accent)
            c.setAlphaF(min(1.0, flash * 1.6))
            p.setPen(QPen(c, 2))
            p.setBrush(Qt.BrushStyle.NoBrush)
            p.drawRoundedRect(rect.adjusted(-1, -1, 1, 1), 9, 9)

    def _paint_spine(self, p, rect, s):
        t = theme()
        W, H, prims, _ = self._spine
        p.save()
        p.translate(rect.topLeft())
        p.scale(s, s)
        mono, sub, bold = mono_font(11, QFont.Weight.DemiBold), ui_font(11), ui_font(13, QFont.Weight.DemiBold)
        arrow_pen = QPen(t.text3, 1.5)
        for prim in prims:
            kind = prim[0]
            if kind == 'band':
                _, r, slot, label, note = prim
                c = QColor(t.lane(slot))
                c.setAlpha(26 if t.dark else 22)
                p.setPen(Qt.PenStyle.NoPen)
                p.setBrush(c)
                p.drawRoundedRect(r, 8, 8)
                p.setPen(t.lane(slot))
                p.setFont(bold)
                p.drawText(QPointF(r.x() + 12, r.center().y() - 2), label)
                if note:
                    p.setPen(t.text2)
                    p.setFont(sub)
                    p.drawText(QPointF(r.x() + 12, r.center().y() + 15), note)
            elif kind == 'box':
                _, r, slot, title, tag = prim
                p.setPen(QPen(t.lane(slot), 1.5))
                p.setBrush(t.card_solid)
                p.drawRoundedRect(r, 6, 6)
                p.setPen(t.text)
                p.setFont(bold)
                p.drawText(QPointF(r.x() + 12, r.y() + 21), title)
                p.setPen(t.text2)
                p.setFont(mono_font(11))
                p.drawText(QPointF(r.x() + 12, r.y() + 38), tag)
            elif kind == 'line':
                _, a, b, _loop = prim
                p.setPen(arrow_pen)
                p.drawLine(a, b)
                self._arrow(p, a, b, t.text3)
            elif kind == 'text':
                _, pt, text, style, anchor = prim
                p.setFont(mono if style == 'mono' else mono_font(11) if style == 'monosub' else sub)
                p.setPen(t.text if style == 'mono' else t.text2)
                fm = QFontMetrics(p.font())
                w = fm.horizontalAdvance(text)
                x = pt.x() - (w / 2 if anchor == 'center' else w if anchor == 'right' else 0)
                p.drawText(QPointF(x, pt.y()), text)
            elif kind == 'pill':
                _, r, text = prim
                p.setPen(QPen(t.text3, 1))
                p.setBrush(t.card_solid)
                p.drawRoundedRect(r, 15, 15)
                p.setPen(t.text)
                p.setFont(mono)
                p.drawText(r, Qt.AlignmentFlag.AlignCenter, text)
            elif kind == 'loop':
                _, path, badge, n = prim
                pen = QPen(t.loop, 1.5, Qt.PenStyle.DashLine)
                pen.setDashPattern([3.3, 2.6])
                p.setPen(pen)
                p.setBrush(Qt.BrushStyle.NoBrush)
                p.drawPath(path)
                end = path.pointAtPercent(1.0)
                before = path.pointAtPercent(0.97)
                self._arrow(p, before, end, t.loop)
                p.setPen(Qt.PenStyle.NoPen)
                p.setBrush(t.loop)
                p.drawEllipse(badge, 7.5, 7.5)
                p.setPen(QColor('#ffffff'))
                p.setFont(mono_font(10, QFont.Weight.DemiBold))
                p.drawText(QRectF(badge.x() - 8, badge.y() - 8, 16, 16), Qt.AlignmentFlag.AlignCenter, str(n))
        p.restore()

    @staticmethod
    def _arrow(p, a, b, color):
        import math
        ang = math.atan2(b.y() - a.y(), b.x() - a.x())
        size = 7
        pts = [b, QPointF(b.x() - size * math.cos(ang - 0.45), b.y() - size * math.sin(ang - 0.45)),
               QPointF(b.x() - size * math.cos(ang + 0.45), b.y() - size * math.sin(ang + 0.45))]
        p.setPen(Qt.PenStyle.NoPen)
        p.setBrush(color)
        p.drawPolygon(QPolygonF(pts))

    def _paint_legend(self, p, rect, n, a, b, text, is_exit):
        t = theme()
        c = rect.y() + 11
        p.setPen(Qt.PenStyle.NoPen)
        p.setBrush(t.text3 if is_exit else t.loop)
        p.drawEllipse(QPointF(rect.x() + 9, c), 9, 9)
        p.setPen(QColor('#ffffff'))
        p.setFont(mono_font(10, QFont.Weight.DemiBold))
        p.drawText(QRectF(rect.x(), c - 9, 18, 18), Qt.AlignmentFlag.AlignCenter, str(n))
        x = rect.x() + 28
        mono, body = mono_font(12), ui_font(12)
        for piece, font, color in ((a, mono, t.accent_fg), (' → ' if b else ' → ', body, t.text2), (b or '', mono, t.accent_fg), ('：' + text if b else text, body, t.text2)):
            if not piece:
                continue
            p.setFont(font)
            p.setPen(color)
            fm = QFontMetrics(font)
            piece = fm.elidedText(piece, Qt.TextElideMode.ElideRight, int(rect.right() - x))
            p.drawText(QPointF(x, c + 4), piece)
            x += fm.horizontalAdvance(piece)

    def _paint_card(self, p, card):
        t, d = theme(), self.data
        s, r = card['stage'], card['rect']
        flash = self.flash[1] if self.flash[0] == s['id'] else 0.0
        self._card_bg(p, r, flash)
        lane = t.lane(d.slot(s.get('lane')))
        badge = QRectF(r.x() + 12, r.y() + 12, 32, 32)
        p.setPen(Qt.PenStyle.NoPen)
        p.setBrush(lane)
        p.drawRoundedRect(badge, 6, 6)
        p.setPen(QColor('#ffffff') if not t.dark else QColor('#000000'))
        p.setFont(mono_font(15, QFont.Weight.DemiBold))
        p.drawText(badge, Qt.AlignmentFlag.AlignCenter, s['id'])
        name_rect = QRectF(r.x() + 54, r.y() + 10, r.width() - 54 - 72, 20)
        p.setFont(ui_font(14, QFont.Weight.DemiBold))
        p.setPen(t.text)
        p.drawText(name_rect, Qt.AlignmentFlag.AlignVCenter, QFontMetrics(p.font()).elidedText(s['name'], Qt.TextElideMode.ElideRight, int(name_rect.width())))
        p.setFont(ui_font(12))
        p.setPen(t.text2)
        meta = f'{d.lane(s.get("lane")).get("label", "")} · {len(s["nodes"])} 步'
        p.drawText(QRectF(r.x() + 54, r.y() + 30, r.width() - 64, 18), Qt.AlignmentFlag.AlignVCenter,
                   QFontMetrics(p.font()).elidedText(meta, Qt.TextElideMode.ElideRight, int(r.width() - 64)))
        sa = card['select_all']
        hover_sa = self.hover == ('stage_all', s['id'])
        if hover_sa:
            p.setPen(Qt.PenStyle.NoPen)
            p.setBrush(t.subtle_hover)
            p.drawRoundedRect(sa, 4, 4)
        p.setPen(t.accent_fg)
        p.setFont(ui_font(12))
        p.drawText(sa, Qt.AlignmentFlag.AlignCenter, '选整段')
        if 'where' in card:
            p.setPen(t.text2)
            p.setFont(ui_font(12))
            p.drawText(card['where'], Qt.AlignmentFlag.AlignVCenter, QFontMetrics(p.font()).elidedText(s['where'], Qt.TextElideMode.ElideRight, int(card['where'].width())))
        if 'states' in card:
            p.setPen(t.text3)
            p.setFont(mono_font(11))
            p.drawText(card['states'], Qt.AlignmentFlag.AlignVCenter, QFontMetrics(p.font()).elidedText(s['states'], Qt.TextElideMode.ElideRight, int(card['states'].width())))
        for row in card['rows']:
            if row[0] == 'group':
                p.setPen(t.text3)
                p.setFont(ui_font(12))
                p.drawText(row[1].adjusted(6, 0, 0, 0), Qt.AlignmentFlag.AlignBottom, row[2])
            else:
                self._paint_item(p, row[1], row[2])
        if 'exit' in card:
            ex = card['exit']
            p.setPen(QPen(t.divider, 1))
            p.drawLine(QPointF(ex.x() - 4, ex.y()), QPointF(ex.right() + 4, ex.y()))
            p.setPen(t.text2)
            p.setFont(ui_font(12))
            p.drawText(ex.adjusted(0, 2, 0, 0), Qt.AlignmentFlag.AlignVCenter,
                       QFontMetrics(p.font()).elidedText('出口：' + s['exit'], Qt.TextElideMode.ElideRight, int(ex.width())))

    def _paint_item(self, p, r, nid):
        t, d, ctl = theme(), self.data, self.ctl
        n = d.by_id[nid]
        selected = nid in ctl.sel_set
        traced = nid in ctl.traced
        dim = ctl.dim_others and not selected and not traced and not (ctl.matches is not None and nid in ctl.matches)
        p.save()
        if dim:
            p.setOpacity(0.38)
        bg = None
        if selected:
            bg = t.accent_soft
        elif traced:
            bg = t.down_soft if ctl.trace_dir == 'down' else t.up_soft
        elif self.hover == ('item', nid):
            bg = QColor(t.subtle_hover)
            bg.setAlphaF(bg.alphaF() * self.hover_t)
        if bg is not None:
            p.setPen(Qt.PenStyle.NoPen)
            p.setBrush(bg)
            p.drawRoundedRect(r, 4, 4)
        if traced and not selected:
            p.setBrush(t.down if ctl.trace_dir == 'down' else t.up)
            p.drawRoundedRect(QRectF(r.x(), r.y() + 4, 3, r.height() - 8), 1.5, 1.5)
        if selected:
            grow = self.pill_t if nid in ctl.just_selected else 1.0
            h = 16 * grow
            p.setBrush(t.accent)
            p.drawRoundedRect(QRectF(r.x(), r.center().y() - h / 2, 3, h), 1.5, 1.5)
        x = r.x() + 10
        p.setFont(mono_font(12))
        p.setPen(t.text2)
        p.drawText(QRectF(x, r.y() + 4, 44, 20), Qt.AlignmentFlag.AlignVCenter, nid)
        badges = []
        mods = d.mlinks.get(nid, {})
        if mods:
            badges.append(f'{len(mods)} 接口')
        if nid in d.recent:
            badges.append('改过')
        bx = r.right() - 8
        p.setFont(ui_font(11))
        fm = QFontMetrics(p.font())
        for text in reversed(badges):
            w = fm.horizontalAdvance(text) + 12
            br = QRectF(bx - w, r.y() + 6, w, 18)
            if text == '改过':
                p.setPen(QPen(t.caution, 1))
                p.setBrush(Qt.BrushStyle.NoBrush)
            else:
                p.setPen(Qt.PenStyle.NoPen)
                p.setBrush(t.subtle_hover)
            p.drawRoundedRect(br, 9, 9)
            p.setPen(t.caution if text == '改过' else t.text2)
            p.drawText(br, Qt.AlignmentFlag.AlignCenter, text)
            bx -= w + 4
        title_rect = QRectF(x + 44, r.y() + 4, bx - (x + 44) - 4, 20)
        p.setFont(ui_font(14))
        p.setPen(t.text)
        p.drawText(title_rect, Qt.AlignmentFlag.AlignVCenter, QFontMetrics(p.font()).elidedText(n['title'], Qt.TextElideMode.ElideRight, int(title_rect.width())))
        files = ' · '.join(list(dict.fromkeys(a.partition(':')[0] for a in n.get('code', [])))[:2])
        p.setFont(mono_font(11))
        p.setPen(t.text3)
        p.drawText(QRectF(x + 44, r.y() + 24, r.width() - 64, 16), Qt.AlignmentFlag.AlignVCenter,
                   QFontMetrics(p.font()).elidedText(files, Qt.TextElideMode.ElideRight, int(r.width() - 64)))
        if self.kb and self.hasFocus() and self.focus_id == nid:
            pen = QPen(t.text, 2)
            p.setPen(pen)
            p.setBrush(Qt.BrushStyle.NoBrush)
            p.drawRoundedRect(r.adjusted(1, 1, -1, -1), 4, 4)
        p.restore()

    # ------------------------------------------------------------------ interaction
    def _hit(self, pos):
        pt = QPointF(pos)
        for rect, payload in self.hits:
            if rect.contains(pt):
                return payload
        return None

    def mouseMoveEvent(self, e):
        hit = self._hit(e.position())
        if hit != self.hover:
            self.hover = hit
            self.setCursor(Qt.CursorShape.PointingHandCursor if hit and hit[0] in ('stage_all', 'ref', 'stage', 'toggle_overview') else Qt.CursorShape.ArrowCursor)
            if hit and hit[0] == 'item' and motion_enabled():
                self.hover_t = 0.0
                self._hover_anim.stop()
                self._hover_anim.start()
            self.update()

    def leaveEvent(self, e):
        self.hover = None
        self.update()

    def mousePressEvent(self, e):
        self.kb = False
        hit = self._hit(e.position())
        if e.button() == Qt.MouseButton.RightButton:
            if hit and hit[0] == 'item':
                if hit[1] not in self.ctl.sel_set:
                    self.ctl.click_item(hit[1], Qt.KeyboardModifier.NoModifier)
                self.ctl.open_menu(hit[1], e.globalPosition().toPoint())
            return
        if e.button() != Qt.MouseButton.LeftButton or not hit:
            return
        kind, payload = hit
        if kind == 'item':
            self.focus_id = payload
            self.ctl.click_item(payload, e.modifiers())
        elif kind == 'stage_all':
            self.ctl.select([n['id'] for n in self.data.stage_by_id[payload]['nodes']])
        elif kind == 'toggle_overview':
            self.overview_open = not self.overview_open
            self.ctl.state['overview_open'] = self.overview_open
            self.relayout()
        elif kind == 'stage':
            self.jump_to_stage(payload)
        elif kind == 'ref':
            if payload in self.data.by_id:
                self.ctl.select([payload], reveal=True)
            else:
                self.jump_to_stage(payload)

    def mouseDoubleClickEvent(self, e):
        hit = self._hit(e.position())
        if hit and hit[0] == 'item':
            self.ctl.show_details()

    def jump_to_stage(self, sid):
        card = next((c for c in self.cards if c['stage']['id'] == sid), None)
        if not card:
            return
        self.scroll.ensureVisible(int(card['rect'].center().x()), int(card['rect'].y()), 0, int(min(card['rect'].height(), self.scroll.viewport().height() - 40)))
        self.flash = (sid, 1.0)
        if motion_enabled():
            self._flash_anim.stop()
            self._flash_anim.start()
        else:
            self.flash = (None, 0.0)
        self.update()

    def ensure_visible(self, nid):
        r = self.items.get(nid)
        if r:
            self.scroll.ensureVisible(int(r.center().x()), int(r.center().y()), 40, int(r.height() + 24))

    def selection_changed(self, new_ids):
        if new_ids and motion_enabled():
            self.pill_t = 0.0
            self._pill_anim.stop()
            self._pill_anim.start()
        self.update()

    def keyPressEvent(self, e):
        d, ctl = self.data, self.ctl
        if not d or not d.nodes:
            return super().keyPressEvent(e)
        key, mods = e.key(), e.modifiers()
        ctrl = bool(mods & Qt.KeyboardModifier.ControlModifier)
        shift = bool(mods & Qt.KeyboardModifier.ShiftModifier)
        order = [nid for c in self.cards for row in c['rows'] if row[0] == 'item' for nid in [row[2]]]
        cur = self.focus_id if self.focus_id in self.items else (ctl.sel[0] if ctl.sel and ctl.sel[0] in self.items else order[0])
        idx = order.index(cur)
        target = None
        if key == Qt.Key.Key_Down:
            target = order[min(idx + 1, len(order) - 1)]
        elif key == Qt.Key.Key_Up:
            target = order[max(idx - 1, 0)]
        elif key == Qt.Key.Key_Home:
            target = order[0]
        elif key == Qt.Key.Key_End:
            target = order[-1]
        elif key in (Qt.Key.Key_Left, Qt.Key.Key_Right):
            ci = next(k for k, c in enumerate(self.cards) if any(row[0] == 'item' and row[2] == cur for row in c['rows']))
            nci = ci + (1 if key == Qt.Key.Key_Right else -1)
            if 0 <= nci < len(self.cards):
                here = [row[2] for row in self.cards[ci]['rows'] if row[0] == 'item']
                there = [row[2] for row in self.cards[nci]['rows'] if row[0] == 'item']
                if there:
                    target = there[min(here.index(cur), len(there) - 1)]
        elif key in (Qt.Key.Key_Space, Qt.Key.Key_Return, Qt.Key.Key_Enter):
            self.kb = True
            if ctrl:
                ctl.toggle(cur)
            else:
                ctl.select([cur], focus=cur)
                if key != Qt.Key.Key_Space:
                    ctl.show_details()
            return
        elif key == Qt.Key.Key_A and ctrl:
            stage = d.stage_of[cur]
            ctl.select([n['id'] for n in stage['nodes']], focus=cur)
            return
        elif key == Qt.Key.Key_Menu or (key == Qt.Key.Key_F10 and shift):
            r = self.items[cur]
            ctl.open_menu(cur, self.mapToGlobal(r.bottomLeft().toPoint() + QPointF(24, 0).toPoint()))
            return
        else:
            return super().keyPressEvent(e)
        if target is None:
            return
        self.kb = True
        self.focus_id = target
        if shift and ctl.anchor and d.line_of(ctl.anchor) == d.line_of(target):
            line = d.line_of(target)
            a, b = sorted((line.index(ctl.anchor), line.index(target)))
            ctl.select(line[a:b + 1], keep_anchor=True, focus=target)
        elif ctrl:
            self.update()
        else:
            ctl.select([target], focus=target)
        self.ensure_visible(target)

    def focusInEvent(self, e):
        self.update()
        super().focusInEvent(e)

    def focusOutEvent(self, e):
        self.update()
        super().focusOutEvent(e)
