"""
Sonar Discord Fix
Keeps Discord muted on your SteelSeries Sonar / headset devices to stop the
screen-share echo. Runs hidden in the system tray and starts with Windows.

Architecture: a tiny local HTTP server (127.0.0.1, random port, secret token)
serves the UI and a JSON API; the window is Chrome/Edge in --app mode. The tray
icon (pystray) owns the process, so closing the window never stops protection.
"""

import base64, ctypes, io, json, os, secrets, subprocess, sys, threading, time, webbrowser
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

import psutil

from src import audio, config
from src.engine import Engine
from src.tray import THEMES, Tray, make_orb, save_ico

APP_VERSION = "2.0.0"
TITLE = "Sonar Discord Fix"
BACKGROUND = "--background" in sys.argv


def resource(*parts):
	base = getattr(sys, "_MEIPASS", os.path.dirname(os.path.abspath(__file__)))
	return os.path.join(base, *parts)


# ── Single instance: a second launch just asks the first one to show its window ──
_k32 = ctypes.windll.kernel32
_u32 = ctypes.windll.user32
_k32.CreateMutexW.restype = ctypes.c_void_p
_k32.CreateEventW.restype = ctypes.c_void_p
_k32.OpenEventW.restype = ctypes.c_void_p
_k32.WaitForSingleObject.argtypes = [ctypes.c_void_p, ctypes.c_uint]
_k32.SetEvent.argtypes = [ctypes.c_void_p]
_u32.GetWindowTextW.argtypes = [ctypes.c_void_p, ctypes.c_wchar_p, ctypes.c_int]
_u32.IsWindowVisible.argtypes = [ctypes.c_void_p]
_u32.GetWindowThreadProcessId.argtypes = [ctypes.c_void_p, ctypes.c_void_p]
_u32.EnumWindows.argtypes = [ctypes.c_void_p, ctypes.c_void_p]
_u32.ShowWindow.argtypes = [ctypes.c_void_p, ctypes.c_int]
_u32.SetForegroundWindow.argtypes = [ctypes.c_void_p]
_u32.LoadImageW.restype = ctypes.c_void_p
_u32.LoadImageW.argtypes = [ctypes.c_void_p, ctypes.c_wchar_p, ctypes.c_uint, ctypes.c_int, ctypes.c_int, ctypes.c_uint]
_u32.SendMessageW.argtypes = [ctypes.c_void_p, ctypes.c_uint, ctypes.c_void_p, ctypes.c_void_p]
_MUTEX_NAME, _EVENT_NAME = "Local\\SonarDiscordFix.Mutex", "Local\\SonarDiscordFix.Show"


def acquire_single_instance():
	"""Returns the show-event handle if we are the first instance, else None."""
	_k32.CreateMutexW(None, False, _MUTEX_NAME)
	if _k32.GetLastError() == 183:  # ERROR_ALREADY_EXISTS
		h = _k32.OpenEventW(0x0002, False, _EVENT_NAME)  # EVENT_MODIFY_STATE
		if h:
			_k32.SetEvent(h)
		return None
	return _k32.CreateEventW(None, False, False, _EVENT_NAME)


def build_html():
	html = open(resource("ui", "index.html"), encoding="utf-8").read()
	css = ""
	for fam, fn in (("Inter", "Inter.woff2"), ("Manrope", "Manrope.woff2")):
		b64 = base64.b64encode(open(resource("assets", "fonts", fn), "rb").read()).decode()
		css += (f"@font-face{{font-family:'{fam}';font-weight:100 900;font-style:normal;"
		        f"src:url(data:font/woff2;base64,{b64}) format('woff2');}}\n")
	return html.replace("/*__FONTS__*/", css)


def find_browser():
	pf, pf86 = os.environ.get("ProgramFiles", r"C:\Program Files"), os.environ.get("ProgramFiles(x86)", r"C:\Program Files (x86)")
	local = os.environ.get("LOCALAPPDATA", "")
	for p in (rf"{pf86}\Microsoft\Edge\Application\msedge.exe", rf"{pf}\Microsoft\Edge\Application\msedge.exe",
	          rf"{pf}\Google\Chrome\Application\chrome.exe", rf"{pf86}\Google\Chrome\Application\chrome.exe",
	          rf"{local}\Google\Chrome\Application\chrome.exe", rf"{pf}\BraveSoftware\Brave-Browser\Application\brave.exe"):
		if os.path.exists(p):
			return p
	return None


class App:
	def __init__(self):
		self.cfg = config.load()
		self.token = secrets.token_urlsafe(16)
		self.port = 0
		self.quitting = False
		self.browser_proc = None
		self.events, self._ev_lock = [], threading.Lock()
		self.engine = Engine(self.emit)
		self.engine.mode = self.cfg["mode"]
		self.engine.on_state(lambda: self.tray.refresh())
		self._icon_png = {}
		self.tray = Tray(lambda: self.cfg["language"], lambda: self.engine.running,
		                 lambda: self.cfg["icon"], self.show_window, self.toggle_protection, self.quit)

	# ── events to the UI (polled) ──
	def emit(self, key, **params):
		with self._ev_lock:
			self.events.append({"key": key, "params": params})
			del self.events[:-400]

	def state(self):
		return {"config": self.cfg, "running": self.engine.running,
		        "muted": self.engine.muted, "version": APP_VERSION}

	# ── window ──
	def _hwnd(self):
		"""Our window only: titled TITLE *and* owned by a process of our browser profile.
		(Matching on the title alone can grab a stale/foreign window.)"""
		key = self._profile().lower()
		found = []

		@ctypes.WINFUNCTYPE(ctypes.c_bool, ctypes.c_void_p, ctypes.c_void_p)
		def cb(hwnd, _):
			buf = ctypes.create_unicode_buffer(256)
			_u32.GetWindowTextW(hwnd, buf, 256)
			if buf.value == TITLE and _u32.IsWindowVisible(hwnd):
				pid = ctypes.c_ulong(0)
				_u32.GetWindowThreadProcessId(hwnd, ctypes.byref(pid))
				try:
					if key in " ".join(psutil.Process(pid.value).cmdline()).lower():
						found.append(hwnd)
						return False
				except Exception:
					pass
			return True

		_u32.EnumWindows(cb, None)
		return found[0] if found else None

	def show_window(self):
		h = self._hwnd()
		if h:
			_u32.ShowWindow(h, 9)  # SW_RESTORE
			_u32.SetForegroundWindow(h)
			return
		url = f"http://127.0.0.1:{self.port}/{self.token}/"
		exe = find_browser()
		if not exe:
			webbrowser.open(url); return
		profile = self._profile()
		self.browser_proc = subprocess.Popen(
			[exe, f"--app={url}", f"--user-data-dir={profile}", "--window-size=1000,800",
			 "--no-first-run", "--no-default-browser-check", "--disable-features=Translate,msEdgeSidebar"],
			creationflags=0x08000000)  # CREATE_NO_WINDOW
		threading.Thread(target=self._set_window_icon, daemon=True).start()

	def icon_png(self, theme):
		if theme not in self._icon_png:
			buf = io.BytesIO()
			make_orb(True, 128, theme).save(buf, "PNG")
			self._icon_png[theme] = buf.getvalue()
		return self._icon_png[theme]

	def _icon_handles(self, theme):
		"""(big, small) HICONs for the theme, loaded from a generated multi-size .ico."""
		ico = os.path.join(os.path.dirname(config._path()), f"icon-{theme}.ico")
		save_ico(ico, theme)
		return (_u32.LoadImageW(None, ico, 1, 64, 64, 0x10),    # IMAGE_ICON, LR_LOADFROMFILE
		        _u32.LoadImageW(None, ico, 1, 32, 32, 0x10))

	def _set_window_icon(self):
		"""Force our icon on the window (title bar + taskbar button) once it exists."""
		handles = {}
		# Chrome re-applies its own (favicon-based) icon now and then: keep ours while the window lives
		seen, misses = False, 0
		while not self.quitting:
			h = self._hwnd()
			if h:
				seen = True
				theme = self.cfg["icon"] if self.cfg["icon"] in THEMES else "light"
				if theme not in handles:
					handles[theme] = self._icon_handles(theme)
				big, small = handles[theme]
				_u32.SendMessageW(h, 0x80, 1, big)    # WM_SETICON, ICON_BIG
				_u32.SendMessageW(h, 0x80, 0, small)  # ICON_SMALL
			else:
				misses += 1
				if seen or misses > 40:
					return
			time.sleep(1)

	def _profile(self):
		return os.path.join(os.path.dirname(config._path()), "ui-profile")

	def kill_orphan_windows(self):
		"""Close browser windows left over from a previous run (e.g. app killed from Task Manager)."""
		key = self._profile().lower()
		for pr in psutil.process_iter(["cmdline"]):
			try:
				if key in " ".join(pr.info["cmdline"] or []).lower():
					pr.kill()
			except Exception:
				pass

	def close_window(self):
		p, self.browser_proc = self.browser_proc, None
		if not p:
			return
		try:
			for c in psutil.Process(p.pid).children(recursive=True):
				c.kill()
			p.kill()
		except Exception:
			pass

	def toggle_protection(self):
		self.set_protection(not self.engine.running)

	def set_protection(self, on):
		self.cfg["protection"] = bool(on)
		config.save(self.cfg)
		self.engine.start() if on else self.engine.stop()

	def quit(self):
		self.quitting = True
		self.engine.stop(quiet=True)
		self.close_window()
		self.tray.stop()

	def watch_show_event(self, handle):
		def loop():
			while _k32.WaitForSingleObject(handle, 0xFFFFFFFF) == 0 and not self.quitting:
				self.show_window()
		threading.Thread(target=loop, daemon=True).start()


class Api:
	"""Methods reachable from the UI as POST /<token>/api/<name> with a JSON array of args."""

	def __init__(self, app):
		self._a = app

	def get_state(self):
		return self._a.state()

	def set_language(self, lang):
		if lang in ("pt-BR", "en"):
			self._a.cfg["language"] = lang
			config.save(self._a.cfg)
			self._a.tray.refresh()
		return self._a.state()

	def set_mode(self, mode):
		a = self._a
		if mode in audio.MODES:
			a.cfg["mode"] = mode
			a.engine.mode = mode
			config.save(a.cfg)
			if a.engine.running:   # release devices that left the selection
				audio.ole32.CoInitialize(None)
				try: audio.unmute_discord_all()
				finally: audio.ole32.CoUninitialize()
		return a.state()

	def set_icon(self, theme):
		if theme in THEMES:
			self._a.cfg["icon"] = theme
			config.save(self._a.cfg)
			self._a.tray.refresh()
		return self._a.state()

	def set_autostart(self, on):
		self._a.cfg["autostart"] = bool(on)
		config.save(self._a.cfg)
		config.set_autostart(bool(on))
		return self._a.state()

	def set_protection(self, on):
		self._a.set_protection(on)
		return self._a.state()

	def complete_setup(self):
		a = self._a
		a.cfg.update(setup_done=True, protection=True)
		config.save(a.cfg)
		config.set_autostart(a.cfg["autostart"])
		a.engine.mode = a.cfg["mode"]
		a.engine.start()
		return a.state()

	def diagnose(self):
		mode = self._a.cfg["mode"]
		threading.Thread(target=lambda: audio.run_diagnostics(self._a.emit, mode), daemon=True).start()
		return True

	def hide(self):
		threading.Timer(0.2, self._a.close_window).start()
		return True

	def quit(self):
		threading.Timer(0.2, self._a.quit).start()
		return True


def make_handler(app, api, html):
	prefix = f"/{app.token}/"

	class H(BaseHTTPRequestHandler):
		def log_message(self, *a): pass

		def _send(self, code, body, ctype="application/json"):
			data = body if isinstance(body, bytes) else body.encode("utf-8")
			self.send_response(code)
			self.send_header("Content-Type", ctype if ctype.startswith("image/") else ctype + "; charset=utf-8")
			self.send_header("Content-Length", str(len(data)))
			self.send_header("Cache-Control", "no-store")
			self.end_headers()
			self.wfile.write(data)

		def do_GET(self):
			path = self.path.split("?")[0]
			if path == prefix:
				return self._send(200, html, "text/html")
			if path.startswith(prefix + "icon/") and path.endswith(".png"):
				theme = path[len(prefix + "icon/"):-4]
				if theme in THEMES:
					return self._send(200, app.icon_png(theme), "image/png")
			if path == prefix + "poll":
				with app._ev_lock:
					ev, app.events = app.events, []
				return self._send(200, json.dumps({"events": ev, "state": app.state()}))
			self._send(404, "{}")

		def do_POST(self):
			path = self.path.split("?")[0]
			if not path.startswith(prefix + "api/"):
				return self._send(404, "{}")
			name = path[len(prefix + "api/"):]
			fn = getattr(api, name, None) if not name.startswith("_") else None
			if not callable(fn):
				return self._send(404, "{}")
			try:
				n = int(self.headers.get("Content-Length") or 0)
				args = json.loads(self.rfile.read(n) or b"[]")
				self._send(200, json.dumps(fn(*args)))
			except Exception as e:
				self._send(500, json.dumps({"error": str(e)}))
	return H


def main():
	if sys.platform != "win32":
		print("This application only works on Windows."); sys.exit(1)
	if "--diag" in sys.argv:
		audio.run_diagnostics(lambda k, **p: print(k, p.get("text") or p or "")); return
	if "--make-icon" in sys.argv:
		save_ico(sys.argv[sys.argv.index("--make-icon") + 1]); return

	show_ev = acquire_single_instance()
	if show_ev is None:
		return

	app = App()
	app.kill_orphan_windows()
	server = ThreadingHTTPServer(("127.0.0.1", 0), make_handler(app, Api(app), build_html()))
	app.port = server.server_address[1]
	threading.Thread(target=server.serve_forever, daemon=True).start()
	app.watch_show_event(show_ev)

	if app.cfg["setup_done"] and app.cfg["protection"]:
		app.engine.start()
	if not (BACKGROUND and app.cfg["setup_done"]):
		app.show_window()        # first run / manual launch: open the window
	app.tray.icon.icon = app.tray.image()
	app.tray.icon.run(setup=lambda icon: (setattr(icon, "visible", True), app.tray.refresh()))
	server.shutdown()


if __name__ == "__main__":
	main()
