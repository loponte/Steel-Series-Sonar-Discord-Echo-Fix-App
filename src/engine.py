"""Background protection loop: keeps Discord muted on the selected devices."""

import threading
from . import audio


class Engine:
	def __init__(self, emit):
		self.emit = emit               # emit(key, **params) -> log/event for the UI
		self.mode = "both"
		self.running = False
		self.muted = 0
		self.interval = 1.0
		self._stop = threading.Event()
		self._thread = None
		self._on_state = lambda: None

	def on_state(self, cb):
		self._on_state = cb

	def start(self):
		if self.running:
			return
		self.running = True
		self.muted = 0
		self._stop.clear()
		self._thread = threading.Thread(target=self._loop, daemon=True)
		self._thread.start()
		self.emit("log_started")
		self._on_state()

	def stop(self, quiet=False):
		if not self.running:
			return
		self.running = False
		self._stop.set()
		if self._thread:
			self._thread.join(timeout=3)
		audio.ole32.CoInitialize(None)
		try:
			audio.unmute_discord_all()
		finally:
			audio.ole32.CoUninitialize()
		self.muted = 0
		if not quiet:
			self.emit("log_stopped")
		self._on_state()

	def _loop(self):
		audio.ole32.CoInitialize(None)
		try:
			while not self._stop.is_set():
				try:
					n = audio.mute_discord_in_sonar(True, self.mode)
					if n != self.muted:
						self.muted = n
						self.emit("log_muted" if n else "log_waiting", n=n)
						self._on_state()
				except Exception as e:
					self.emit("log_error", msg=str(e))
				self._stop.wait(self.interval)
		finally:
			audio.ole32.CoUninitialize()
