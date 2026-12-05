"""全图 view: every stage, step and interface module with all relations; pan, zoom, trace."""
import math

from PyQt6.QtCore import QPointF, QRectF, Qt, QVariantAnimation, pyqtSignal
from PyQt6.QtGui import QColor, QFont, QFontMetrics, QPainter, QPainterPath, QPen, QPolygonF, QTransform
from PyQt6.QtWidgets import QWidget

from board import fit, units
from fluent import PAGE, curve, group_icon, mono_font, motion_enabled, svg_pixmap, theme, ui_font

STEP_W, STEP_H, STEP_GAP, PAD, HEAD = 224, 36, 8, 12, 46
COL_GAP, ROW_GAP, MAX_COLS = 72, 64, 5
MOD_W, MOD_H, MOD_GAP = 212, 34, 8


class GraphView(QWidget):
    zoomChanged = pyqtSignal(float)

    def __init__(self, ctl):
        super().__init__()
        self.ctl = ctl
        self.data = None
        self.collapsed = False
        self.show_modules = True
        self.all_edges = False
        self.k, self.tx, self.ty = 1.0, 0.0, 0.0
        self.boxes, self.clusters, self.mod_clusters, self.system_boxes, self.edges = {}, [], [], [], []
        self.size_w = self.size_h = 1
        self.hover = None
        self.drag = None
        self.setMouseTracking(True)
        self.setFocusPolicy(Qt.FocusPolicy.StrongFocus)
        self._cam = QVariantAnimation(self, duration=PAGE, startValue=0.0, endValue=1.0)
        self._cam.setEasingCurve(curve())
        self._cam.valueChanged.connect(self._cam_step)
        self._cam_from = self._cam_to = None
        self._fitted = False

    # ------------------------------------------------------------------ layout
    def set_data(self, data, keep_view=False):
        self.data = data
        self.relayout()
        if not keep_view or not self._fitted:
            self._fitted = False
            if self.width() > 50:
                self.fit(instant=True)
                self._fitted = True
        self.update()

    def relayout(self):
        d = self.data
        self.boxes, self.clusters, self.mod_clusters, self.system_boxes, self.edges = {}, [], [], [], []
        if not d:
            return
        y0, max_x = 24.0, 0.0
        groups = [(None, d.stages)]
        if d.systems:
            known = {s['id'] for s in d.systems}
            groups = [(s, [x for x in d.stages if x.get('system') == s['id']]) for s in d.systems]
            groups.append((None, [x for x in d.stages if x.get('system') not in known]))
        for sys_, stages in groups:
            if not stages:
                continue
            top = y0
            if sys_:
                y0 += 30
            rows = []
            for part in ([s for s in stages if s.get('main')], [s for s in stages if not s.get('main')]):
                rows += [part[i:i + MAX_COLS] for i in range(0, len(part), MAX_COLS)]
            for row in rows:
                x, row_h = 24.0, 0.0
                for s in row:
                    groups_n = sum(1 for n in s['nodes'] if n.get('group'))
                    h = 64 if self.collapsed else HEAD + len(s['nodes']) * (STEP_H + STEP_GAP) + PAD - STEP_GAP + groups_n * 18
                    w = STEP_W + PAD * 2
                    self.clusters.append(dict(stage=s, rect=QRectF(x, y0, w, h)))
                    if self.collapsed:
                        self.boxes[s['id']] = dict(id=s['id'], rect=QRectF(x + PAD, y0 + 18, STEP_W, 34), kind='stage', stage=s)
                    else:
                        ny = y0 + HEAD
                        for n in s['nodes']:
                            if n.get('group'):
                                ny += 18
                            self.boxes[n['id']] = dict(id=n['id'], rect=QRectF(x + PAD, ny, STEP_W, STEP_H), kind='step', node=n)
                            ny += STEP_H + STEP_GAP
                    x += w + COL_GAP
                    row_h = max(row_h, h)
                max_x = max(max_x, x - COL_GAP)
                y0 += row_h + ROW_GAP
            if sys_:
                self.system_boxes.append(dict(sys=sys_, rect=QRectF(8, top, max_x + 8, y0 - top - ROW_GAP / 2)))
                y0 += 12
        if self.show_modules and d.modules:
            by_group = {}
            for m in d.modules:
                by_group.setdefault(m.get('group') or '其他', []).append(m)
            x, row_h = 24.0, 0.0
            limit = max(max_x, 4 * (MOD_W + PAD * 2 + COL_GAP))
            for g, mods in by_group.items():
                cols = 2 if len(mods) > 8 else 1
                rows = math.ceil(len(mods) / cols)
                w = cols * MOD_W + (cols - 1) * MOD_GAP + PAD * 2
                h = HEAD + rows * (MOD_H + MOD_GAP) + PAD - MOD_GAP
                if x + w > limit + 24 and x > 24:
                    x, y0, row_h = 24.0, y0 + row_h + ROW_GAP, 0.0
                self.mod_clusters.append(dict(group=g, rect=QRectF(x, y0, w, h), count=len(mods)))
                for i, m in enumerate(mods):
                    c, r = i % cols, i // cols
                    self.boxes[m['id']] = dict(id=m['id'], rect=QRectF(x + PAD + c * (MOD_W + MOD_GAP), y0 + HEAD + r * (MOD_H + MOD_GAP), MOD_W, MOD_H),
                                               kind='mod', mod=m)
                x += w + COL_GAP
                row_h = max(row_h, h)
                max_x = max(max_x, x - COL_GAP)
            y0 += row_h + ROW_GAP
        self.size_w, self.size_h = max_x + 48, y0

        def visible(i):
            if i in self.boxes:
                return i
            if self.collapsed and i in d.by_id:
                return d.stage_of[i]['id']
            return None
        seen = set()
        for e in d.edges:
            if e.get('trace_only'):
                continue
            s, t = visible(e['source']), visible(e['target'])
            if not s or not t or s == t:
                continue
            key = (s, t, e['kind'])
            if key in seen:
                continue
            seen.add(key)
            path, mid = self._edge_path(self.boxes[s]['rect'], self.boxes[t]['rect'], e['kind'])
            self.edges.append(dict(e=e, s=s, t=t, path=path, mid=mid))

    @staticmethod
    def _edge_path(a, b, kind):
        path = QPainterPath()
        ax, ay, bx, by = a.center().x(), a.center().y(), b.center().x(), b.center().y()
        if kind == 'seq' and abs(ax - bx) < 2:
            path.moveTo(ax, a.bottom())
            path.lineTo(bx, b.top() - 2)
            return path, QPointF(ax, (a.bottom() + b.top()) / 2)
        if b.left() > a.right() + 8:
            x1, y1, x2, y2 = a.right(), ay, b.left() - 2, by
            dx = max(40.0, (x2 - x1) / 2)
            path.moveTo(x1, y1)
            path.cubicTo(x1 + dx, y1, x2 - dx, y2, x2, y2)
        elif b.right() < a.left() - 8:
            x1, y1, x2, y2 = a.left(), ay, b.right() + 2, by
            dx = max(40.0, (x1 - x2) / 2)
            path.moveTo(x1, y1)
            path.cubicTo(x1 - dx, y1, x2 + dx, y2, x2, y2)
        elif b.top() > a.top():
            x1, y1, x2, y2 = ax, a.bottom(), bx, b.top() - 2
            dy = max(30.0, (y2 - y1) / 2)
            path.moveTo(x1, y1)
            path.cubicTo(x1, y1 + dy, x2, y2 - dy, x2, y2)
        else:
            x1, y1, x2, y2 = a.right(), ay, b.right() + 2, by
            out = 50 + min(80.0, abs(y1 - y2) / 6)
            path.moveTo(x1, y1)
            path.cubicTo(x1 + out, y1, x2 + out, y2, x2, y2)
        return path, path.pointAtPercent(0.5)

    # ------------------------------------------------------------------ camera
    def transform(self):
        return QTransform(self.k, 0, 0, self.k, self.tx, self.ty)

    def to_world(self, pt):
        return QPointF((pt.x() - self.tx) / self.k, (pt.y() - self.ty) / self.k)

    def set_view(self, k, tx, ty):
        self.k, self.tx, self.ty = k, tx, ty
        self.zoomChanged.emit(k)
        self.update()

    def animate_to(self, k, tx, ty, ms=PAGE):
        if not motion_enabled():
            self.set_view(k, tx, ty)
            return
        self._cam.stop()
        self._cam.setDuration(ms)
        self._cam_from, self._cam_to = (self.k, self.tx, self.ty), (k, tx, ty)
        self._cam.start()

    def _cam_step(self, v):
        if not self._cam_from:
            return
        a, b = self._cam_from, self._cam_to
        self.set_view(*(a[i] + (b[i] - a[i]) * v for i in range(3)))

    def fit(self, instant=False):
        w, h = max(1, self.width()), max(1, self.height())
        k = max(0.15, min(1.2, min((w - 32) / self.size_w, (h - 32) / self.size_h)))
        target = (k, (w - self.size_w * k) / 2, max(16.0, (h - self.size_h * k) / 2))
        if instant:
            self._cam.stop()
            self.set_view(*target)
        else:
            self.animate_to(*target)

    def zoom_by(self, f, at=None, instant=False):
        at = at or QPointF(self.width() / 2, self.height() / 2)
        k = max(0.15, min(2.5, self.k * f))
        tx = at.x() - (at.x() - self.tx) * (k / self.k)
        ty = at.y() - (at.y() - self.ty) * (k / self.k)
        if instant:
            self._cam.stop()
            self.set_view(k, tx, ty)
        else:
            self.animate_to(k, tx, ty, 200)

    def zoom_to(self, k):
        self.zoom_by(k / self.k, instant=True)

    def reveal(self, i):
        box = self.boxes.get(i)
        if not box and self.data and i in self.data.by_id:
            box = self.boxes.get(self.data.stage_of[i]['id'])
        if not box:
            return
        k = max(self.k, 0.85)
        c = box['rect'].center()
        self.animate_to(k, self.width() / 2 - c.x() * k, self.height() / 2 - c.y() * k)

    # ------------------------------------------------------------------ painting
    def _ids(self, box_id):
        d = self.data
        if box_id in d.stage_by_id and box_id not in d.by_id:
            return [n['id'] for n in d.stage_by_id[box_id]['nodes']]
        return [box_id]

    def paintEvent(self, e):
        if not self.data:
            return
        t, ctl, d = theme(), self.ctl, self.data
        p = QPainter(self)
        p.setRenderHint(QPainter.RenderHint.Antialiasing)
        p.setRenderHint(QPainter.RenderHint.TextAntialiasing)
        p.setTransform(self.transform())
        view = self.to_world(QPointF(0, 0)), self.to_world(QPointF(self.width(), self.height()))
        vis = QRectF(view[0], view[1])
        sel, traced, matches = ctl.sel_set, ctl.traced, ctl.matches
        active = bool(traced) or matches is not None

        def lit(box_id):
            ids = self._ids(box_id)
            return any(i in sel or i in traced or (matches is not None and i in matches) for i in ids)
        # systems and clusters
        for sb in self.system_boxes:
            pen = QPen(t.divider, 1, Qt.PenStyle.DashLine)
            p.setPen(pen)
            p.setBrush(Qt.BrushStyle.NoBrush)
            p.drawRoundedRect(sb['rect'], 12, 12)
            p.setPen(t.text2)
            p.setFont(ui_font(13, QFont.Weight.DemiBold))
            p.drawText(QPointF(sb['rect'].x() + 16, sb['rect'].y() + 20), sb['sys'].get('label') or sb['sys']['id'])
        for c in self.clusters:
            if not c['rect'].intersects(vis):
                continue
            s = c['stage']
            p.setOpacity(0.3 if active and not any(lit(n['id']) for n in s['nodes']) and not lit(s['id']) else 1.0)
            self._cluster(p, c['rect'], f'{s["id"]} {s["name"]}', f'{d.lane(s.get("lane")).get("label", "")} · {len(s["nodes"])} 步', t.lane(d.slot(s.get('lane'))))
        p.setOpacity(1.0)
        for c in self.mod_clusters:
            if c['rect'].intersects(vis):
                self._cluster(p, c['rect'], '接口 · ' + c['group'], f'{c["count"]} 个模块', t.text3)
        # edges
        focus = bool(sel) or bool(traced)
        hover = self.hover
        for ed in self.edges:
            kind = ed['e']['kind']
            s_ids, t_ids = self._ids(ed['s']), self._ids(ed['t'])
            touches_sel = any(i in sel for i in s_ids + t_ids)
            touches_hover = hover in (ed['s'], ed['t'])
            on_trace = bool(traced) and kind != 'loop' and all(any(i in sel or i in traced for i in ids) for ids in (s_ids, t_ids))
            hot = touches_sel or touches_hover
            if kind in ('uses', 'via') and not (self.all_edges or hot or on_trace):
                if not sel and not traced:
                    continue
            color, width, style = QColor(t.text3), 1.2, Qt.PenStyle.SolidLine
            if kind == 'seq':
                color, width = QColor(t.divider), 1.5
            elif kind == 'handoff':
                color, width = QColor(t.text2), 1.6
            elif kind == 'loop':
                color, style = QColor(t.loop), Qt.PenStyle.DashLine
            elif kind == 'link':
                color = QColor(t.accent)
            elif kind == 'uses':
                style = Qt.PenStyle.DashLine
                color.setAlphaF(0.35)
            elif kind == 'via':
                style = Qt.PenStyle.DotLine
                color.setAlphaF(0.5)
            if on_trace:
                color, width = QColor(t.down if ctl.trace_dir == 'down' else t.up), 2.0
            elif hot:
                color, width = QColor(t.accent if kind in ('uses', 'via') else color), 2.0
                color.setAlphaF(1.0)
            elif focus:
                color.setAlphaF(color.alphaF() * 0.15)
            pen = QPen(color, width, style)
            if style == Qt.PenStyle.DashLine:
                pen.setDashPattern([4, 3])
            p.setPen(pen)
            p.setBrush(Qt.BrushStyle.NoBrush)
            p.drawPath(ed['path'])
            if kind != 'via':
                end, before = ed['path'].pointAtPercent(1.0), ed['path'].pointAtPercent(0.985)
                self._arrow(p, before, end, color)
            label = ed['e'].get('label')
            if label and self.k > 0.35 and (kind in ('handoff', 'loop', 'link') or (kind == 'uses' and (hot or on_trace))):
                self._edge_label(p, ed['mid'], fit(label, 20), t.loop if kind == 'loop' else t.text2)
        # nodes
        for box in self.boxes.values():
            r = box['rect']
            if not r.intersects(vis):
                continue
            ids = self._ids(box['id'])
            is_sel = any(i in sel for i in ids)
            is_tr = any(i in traced for i in ids)
            dim = active and not lit(box['id'])
            p.setOpacity(0.3 if dim else 1.0)
            kind = box['kind']
            fill = t.card_solid if kind != 'mod' else t.layer_solid
            stroke, sw = QColor(t.card_stroke if kind != 'mod' else t.divider), 1.0
            if hover == box['id']:
                stroke = QColor(t.text3)
            if is_tr:
                stroke, sw = QColor(t.down if ctl.trace_dir == 'down' else t.up), 2.0
            if is_sel:
                stroke, sw = QColor(t.accent), 2.0
            p.setPen(QPen(stroke, sw))
            p.setBrush(fill)
            radius = r.height() / 2 if kind == 'mod' else 4
            p.drawRoundedRect(r, radius, radius)
            if is_sel:
                p.setPen(Qt.PenStyle.NoPen)
                p.setBrush(t.accent_soft)
                p.drawRoundedRect(r, radius, radius)
            if kind == 'mod':
                m = box['mod']
                if self.k > 0.3:
                    p.drawPixmap(QPointF(r.x() + 10, r.y() + 9), svg_pixmap(group_icon(m.get('group')), t.text2))
                    p.setPen(t.text)
                    p.setFont(ui_font(12, QFont.Weight.DemiBold))
                    p.drawText(QRectF(r.x() + 32, r.y(), r.width() - 100, r.height()), Qt.AlignmentFlag.AlignVCenter,
                               QFontMetrics(p.font()).elidedText(m['name'], Qt.TextElideMode.ElideRight, int(r.width() - 100)))
                    p.setPen(t.text2)
                    p.setFont(ui_font(11))
                    p.drawText(QRectF(r.right() - 74, r.y(), 64, r.height()), Qt.AlignmentFlag.AlignVCenter | Qt.AlignmentFlag.AlignRight,
                               QFontMetrics(p.font()).elidedText(m.get('kind', ''), Qt.TextElideMode.ElideRight, 64))
            else:
                lane_id = box['stage'].get('lane') if kind == 'stage' else d.stage_of[box['id']].get('lane')
                p.setPen(Qt.PenStyle.NoPen)
                p.setBrush(t.lane(d.slot(lane_id)))
                p.drawRoundedRect(QRectF(r.x(), r.center().y() - 8, 3, 16), 1.5, 1.5)
                if self.k > 0.28:
                    p.setPen(t.text2)
                    p.setFont(mono_font(11))
                    p.drawText(QRectF(r.x() + 12, r.y(), 40, r.height()), Qt.AlignmentFlag.AlignVCenter, box['id'])
                    p.setPen(t.text)
                    p.setFont(ui_font(12))
                    text = box['node']['title'] if kind == 'step' else f'{len(box["stage"]["nodes"])} 步：' + '、'.join(n['title'] for n in box['stage']['nodes'])
                    p.drawText(QRectF(r.x() + 52, r.y(), r.width() - 60, r.height()), Qt.AlignmentFlag.AlignVCenter,
                               QFontMetrics(p.font()).elidedText(text, Qt.TextElideMode.ElideRight, int(r.width() - 60)))
                    if kind == 'step' and box['id'] in d.recent:
                        p.setPen(QPen(t.caution, 1))
                        p.setBrush(Qt.BrushStyle.NoBrush)
                        p.drawEllipse(QPointF(r.right() - 8, r.y() + 8), 3, 3)
        p.setOpacity(1.0)
        if self.hasFocus() and self.kb_focus:
            p.resetTransform()
            p.setPen(QPen(t.text, 2))
            p.setBrush(Qt.BrushStyle.NoBrush)
            p.drawRoundedRect(QRectF(self.rect()).adjusted(1, 1, -1, -1), 6, 6)
        p.end()

    kb_focus = False

    def _cluster(self, p, rect, title, sub, bar):
        t = theme()
        p.setPen(QPen(t.card_stroke, 1))
        p.setBrush(t.card)
        p.drawRoundedRect(rect, 8, 8)
        p.setPen(Qt.PenStyle.NoPen)
        p.setBrush(bar)
        p.drawRoundedRect(QRectF(rect.x(), rect.y() + 10, 3, 16), 1.5, 1.5)
        if self.k > 0.25:
            p.setPen(t.text)
            p.setFont(ui_font(13, QFont.Weight.DemiBold))
            p.drawText(QPointF(rect.x() + 14, rect.y() + 22), fit(title, 26))
            p.setPen(t.text2)
            p.setFont(ui_font(11))
            p.drawText(QPointF(rect.x() + 14, rect.y() + 37), fit(sub, 30))

    @staticmethod
    def _arrow(p, a, b, color):
        ang = math.atan2(b.y() - a.y(), b.x() - a.x())
        size = 6.5
        pts = [b, QPointF(b.x() - size * math.cos(ang - 0.45), b.y() - size * math.sin(ang - 0.45)),
               QPointF(b.x() - size * math.cos(ang + 0.45), b.y() - size * math.sin(ang + 0.45))]
        p.setPen(Qt.PenStyle.NoPen)
        p.setBrush(color)
        p.drawPolygon(QPolygonF(pts))

    @staticmethod
    def _edge_label(p, mid, text, color):
        t = theme()
        p.setFont(ui_font(11))
        fm = QFontMetrics(p.font())
        w = fm.horizontalAdvance(text) + 12
        r = QRectF(mid.x() - w / 2, mid.y() - 9, w, 18)
        p.setPen(QPen(t.divider, 1))
        p.setBrush(t.card_solid)
        p.drawRoundedRect(r, 9, 9)
        p.setPen(color)
        p.drawText(r, Qt.AlignmentFlag.AlignCenter, text)

    # ------------------------------------------------------------------ interaction
    def box_at(self, pos):
        w = self.to_world(QPointF(pos))
        for box in reversed(list(self.boxes.values())):
            if box['rect'].contains(w):
                return box
        return None

    def mousePressEvent(self, e):
        self.kb_focus = False
        self.setFocus()
        box = self.box_at(e.position())
        if e.button() == Qt.MouseButton.RightButton:
            if box and box['kind'] != 'stage':
                if box['id'] not in self.ctl.sel_set:
                    self.ctl.click_item(box['id'], Qt.KeyboardModifier.NoModifier)
                self.ctl.open_menu(box['id'], e.globalPosition().toPoint())
            return
        if e.button() in (Qt.MouseButton.LeftButton, Qt.MouseButton.MiddleButton) and (not box or e.button() == Qt.MouseButton.MiddleButton):
            self._cam.stop()
            self.drag = (e.position(), self.tx, self.ty, False)
            self.setCursor(Qt.CursorShape.ClosedHandCursor)
            return
        if box and e.button() == Qt.MouseButton.LeftButton:
            if box['kind'] == 'stage':
                self.ctl.select([n['id'] for n in box['stage']['nodes']])
            else:
                self.ctl.click_item(box['id'], e.modifiers())

    def mouseMoveEvent(self, e):
        if self.drag:
            start, tx, ty, _ = self.drag
            delta = e.position() - start
            self.drag = (start, tx, ty, True)
            self.set_view(self.k, tx + delta.x(), ty + delta.y())
            return
        box = self.box_at(e.position())
        hid = box['id'] if box else None
        if hid != self.hover:
            self.hover = hid
            self.setCursor(Qt.CursorShape.PointingHandCursor if box else Qt.CursorShape.OpenHandCursor)
            if box:
                tip = box['mod']['name'] + f'（{box["mod"].get("kind", "")}）' if box['kind'] == 'mod' else (
                    f'{box["stage"]["id"]} {box["stage"]["name"]}' if box['kind'] == 'stage' else f'{box["id"]} {box["node"]["title"]}')
                self.setToolTip(tip)
            else:
                self.setToolTip('')
            self.update()

    def mouseReleaseEvent(self, e):
        if self.drag:
            self.drag = None
            self.setCursor(Qt.CursorShape.OpenHandCursor)

    def mouseDoubleClickEvent(self, e):
        box = self.box_at(e.position())
        if box and box['kind'] == 'stage':
            self.ctl.set_graph_option('collapsed', False)
        elif box:
            self.ctl.show_details()

    def leaveEvent(self, e):
        self.hover = None
        self.update()

    def wheelEvent(self, e):
        self._cam.stop()
        mods = e.modifiers()
        delta = e.angleDelta()
        if mods & Qt.KeyboardModifier.ControlModifier:
            self.zoom_by(math.exp(delta.y() * 0.0022), e.position(), instant=True)
        else:
            dx, dy = (delta.y(), 0) if mods & Qt.KeyboardModifier.ShiftModifier else (delta.x(), delta.y())
            self.set_view(self.k, self.tx + dx, self.ty + dy)

    def keyPressEvent(self, e):
        key = e.key()
        step = 60
        self.kb_focus = True
        if key == Qt.Key.Key_Left:
            self.animate_to(self.k, self.tx + step, self.ty, 120)
        elif key == Qt.Key.Key_Right:
            self.animate_to(self.k, self.tx - step, self.ty, 120)
        elif key == Qt.Key.Key_Up:
            self.animate_to(self.k, self.tx, self.ty + step, 120)
        elif key == Qt.Key.Key_Down:
            self.animate_to(self.k, self.tx, self.ty - step, 120)
        elif key in (Qt.Key.Key_Plus, Qt.Key.Key_Equal):
            self.zoom_by(1.2)
        elif key == Qt.Key.Key_Minus:
            self.zoom_by(1 / 1.2)
        elif key == Qt.Key.Key_0:
            self.fit()
        else:
            return super().keyPressEvent(e)

    def resizeEvent(self, e):
        if not self._fitted and self.data and self.width() > 50:
            self.fit(instant=True)
            self._fitted = True
        super().resizeEvent(e)
