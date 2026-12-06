"""System tray icon: a glowing orb in the palette of the design reference."""

import pystray
from PIL import Image, ImageDraw

# Palette (authkit reference): midnight canvas, frost blue/highlight, periwinkle glint.
CANVAS = (5, 6, 15)
FROST_LIGHT = (216, 236, 248)
FROST_BLUE = (152, 192, 239)
GLINT = (194, 204, 255)
MUTED = (129, 137, 155)

TRAY_TEXT = {
	"pt-BR": {"open": "Abrir", "pause": "Pausar proteção", "resume": "Retomar proteção",
	          "quit": "Sair", "on": "Proteção ativa", "off": "Proteção pausada"},
	"en":    {"open": "Open", "pause": "Pause protection", "resume": "Resume protection",
	          "quit": "Quit", "on": "Protection active", "off": "Protection paused"},
}


def make_orb(active: bool, size: int = 64) -> Image.Image:
	"""Flat, high-contrast orb: periwinkle ring, thin dark gap, solid frost-blue core
	with one small highlight. Flat colors stay sharp at 16-32px (gradients/glow blur)."""
	S = 512
	img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
	d = ImageDraw.Draw(img)
	c = S / 2
	ring, core, spot = (GLINT, FROST_BLUE, FROST_LIGHT) if active else (MUTED, (110, 118, 136), (150, 158, 176))
	d.ellipse([12, 12, S - 12, S - 12], fill=CANVAS + (255,))
	d.ellipse([12, 12, S - 12, S - 12], outline=ring + (255,), width=52)
	r = S * 0.325
	d.ellipse([c - r, c - r, c + r, c + r], fill=core + (255,))
	rs = S * 0.105
	sx, sy = c - r * 0.38, c - r * 0.42
	d.ellipse([sx - rs, sy - rs, sx + rs, sy + rs], fill=spot + (255,))
	return img.resize((size, size), Image.LANCZOS)


def save_ico(path: str) -> None:
	"""Multi-size .ico, each frame rendered at its own size (sharp at every DPI)."""
	sizes = [16, 20, 24, 32, 40, 48, 64, 96, 128, 256]
	frames = [make_orb(True, n) for n in sizes]
	frames[-1].save(path, format="ICO", sizes=[(n, n) for n in sizes], append_images=frames[:-1])


class Tray:
	def __init__(self, get_lang, is_active, on_open, on_toggle, on_quit):
		self.get_lang, self.is_active = get_lang, is_active
		self.on_open, self.on_toggle, self.on_quit = on_open, on_toggle, on_quit
		self._imgs = {True: make_orb(True), False: make_orb(False)}
		self.icon = pystray.Icon("SonarDiscordFix", self._imgs[False], "Sonar Discord Fix", self._menu())

	def _t(self, k):
		return TRAY_TEXT.get(self.get_lang() or "en", TRAY_TEXT["en"])[k]

	def _menu(self):
		return pystray.Menu(
			pystray.MenuItem(lambda _: self._t("open"), lambda *_: self.on_open(), default=True),
			pystray.MenuItem(lambda _: self._t("pause") if self.is_active() else self._t("resume"),
			                 lambda *_: self.on_toggle()),
			pystray.Menu.SEPARATOR,
			pystray.MenuItem(lambda _: self._t("quit"), lambda *_: self.on_quit()),
		)

	def refresh(self):
		try:
			a = self.is_active()
			self.icon.icon = self._imgs[a]
			self.icon.title = "Sonar Discord Fix — " + self._t("on" if a else "off")
			self.icon.update_menu()
		except Exception:
			pass  # icon not running yet

	def start(self):
		self.refresh()
		self.icon.run_detached()

	def stop(self):
		try: self.icon.stop()
		except Exception: pass
