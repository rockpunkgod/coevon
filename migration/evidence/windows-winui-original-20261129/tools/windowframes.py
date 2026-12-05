"""Count composited changes in a single ArchMap HWND without saving captured pixels."""
import csv
import threading
import time
import zlib

from windows_capture import WindowsCapture


class WindowFrames:
    def __init__(self, hwnd):
        self.rows = []
        self.ready = threading.Event()
        self.capture = WindowsCapture(window_hwnd=hwnd, cursor_capture=False,
                                      draw_border=False, minimum_update_interval=0)

        @self.capture.event
        def on_frame_arrived(frame, capture_control):
            image = frame.frame_buffer
            h, w = image.shape[:2]
            canvas = image[int(h*.30):int(h*.66):3, int(w*.19):int(w*.54):3, :3]
            self.rows.append((time.time_ns()/1e6, frame.timespan,
                              zlib.crc32(canvas.tobytes()), w, h))
            self.ready.set()

        @self.capture.event
        def on_closed():
            pass

        self.control = self.capture.start_free_threaded()
        if not self.ready.wait(7):
            self.control.stop()
            raise RuntimeError("WGC did not receive an initial frame for the requested HWND")

    def finish(self, out, begin, end, summary, filename='window-frames.csv'):
        self.control.stop()
        with (out/filename).open('w', newline='') as f:
            writer = csv.writer(f)
            writer.writerow(['callback_wall_ms','wgc_system_relative_100ns',
                             'canvas_crc32','width','height'])
            writer.writerows(self.rows)
        inside = [r for r in self.rows if begin <= r[0] <= end]
        changes = [r for idx,r in enumerate(inside) if idx == 0 or r[2] != inside[idx-1][2]]

        def intervals(rows):
            return [(b[1]-a[1])/10_000 for a,b in zip(rows,rows[1:])]

        return dict(api='Windows.Graphics.Capture by HWND, cursor disabled, sampled center canvas pixels only',
                    timestamps='Direct3D11CaptureFrame.SystemRelativeTime in 100 ns',
                    application_interval_boundary='callback UTC wall time',
                    captures=len(inside),consecutive_distinct_canvas_frames=len(changes),
                    capture_intervals_ms=summary(intervals(inside)),
                    distinct_canvas_intervals_ms=summary(intervals(changes)),
                    observed_distinct_per_second=round(len(changes)*1000/(end-begin),2),
                    long_distinct_intervals_above_25ms=sum(x>25 for x in intervals(changes)),
                    scope='composited frames delivered by WGC; renderer present and physical scanout unobserved')
