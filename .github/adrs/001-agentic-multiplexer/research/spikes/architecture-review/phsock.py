# The daemon's socket from Python: frames, one request per connection, and an
# attached whole-screen client that reads frames and notes when they came.
import base64, json, os, socket, struct, threading, time


def frame(kind, payload):
    return kind + struct.pack(">I", len(payload)) + payload


def read_frame(f):
    h = f.read(5)
    if len(h) < 5:
        return None, b""
    return h[:1], f.read(struct.unpack(">I", h[1:])[0])


def connect(sock, req):
    s = socket.socket(socket.AF_UNIX)
    s.connect(sock)
    if isinstance(req.get("data"), bytes):
        req = {**req, "data": base64.b64encode(req["data"]).decode()}
    s.sendall(frame(b"J", json.dumps(req).encode()))
    f = s.makefile("rb")
    return s, f, json.loads(read_frame(f)[1] or b"{}")


def do(sock, op, **kw):
    s, f, r = connect(sock, {"op": op, **kw})
    f.close()
    s.close()
    return r


class Ui:
    def __init__(self, sock, cols, rows):
        self.s, self.f, r = connect(sock, {"op": "ui", "cols": cols, "rows": rows})
        assert r["ok"], r
        self.frames, self.bytes, self.last, self.new = 0, 0, b"", threading.Condition()
        threading.Thread(target=self.read, daemon=True).start()

    def read(self):
        while True:
            try:
                k, p = read_frame(self.f)
            except (OSError, ValueError):
                return
            if k is None:
                return
            with self.new:
                self.frames += 1
                self.bytes += len(p)
                self.last = p
                self.new.notify_all()

    def type(self, b):
        self.s.sendall(frame(b"I", b))
