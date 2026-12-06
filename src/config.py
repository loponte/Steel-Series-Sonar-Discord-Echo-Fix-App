"""Persistent settings and the Windows startup (Run key) entry."""

import json, os, sys, winreg

APP_ID = "SonarDiscordFix"
LEGACY_RUN_NAMES = ("SteelSeries Sonar Discord Echo Fix",)
RUN_KEY = r"Software\Microsoft\Windows\CurrentVersion\Run"

DEFAULTS = {
	"language": None,       # "pt-BR" | "en"; None until the user picks one in setup
	"mode": "both",         # "microphone" | "headset" | "both"
	"autostart": True,      # launch with Windows, hidden in the tray
	"protection": True,     # protection on/off (kept across restarts)
	"icon": "light",        # tray/window icon theme: "light" | "dark"
	"setup_done": False,
}


def _path() -> str:
	d = os.environ.get("SONARFIX_DIR")  # override, used by tests
	if not d:
		d = os.path.join(os.environ.get("APPDATA") or os.path.expanduser("~"), APP_ID)
	os.makedirs(d, exist_ok=True)
	return os.path.join(d, "config.json")


def load() -> dict:
	cfg = dict(DEFAULTS)
	try:
		with open(_path(), encoding="utf-8") as f:
			data = json.load(f)
		cfg.update({k: v for k, v in data.items() if k in DEFAULTS})
	except Exception:
		pass
	return cfg


def save(cfg: dict) -> None:
	try:
		with open(_path(), "w", encoding="utf-8") as f:
			json.dump(cfg, f, indent=2)
	except Exception:
		pass


def _launch_command() -> str:
	if getattr(sys, "frozen", False):
		return f'"{sys.executable}" --background'
	pyw = os.path.join(os.path.dirname(sys.executable), "pythonw.exe")
	exe = pyw if os.path.exists(pyw) else sys.executable
	script = os.path.abspath(sys.argv[0])
	return f'"{exe}" "{script}" --background'


def set_autostart(enable: bool) -> None:
	"""Add/remove the Run entry. Always removes the legacy entry, which started
	the app with a visible window and never restored protection."""
	try:
		key = winreg.OpenKey(winreg.HKEY_CURRENT_USER, RUN_KEY, 0, winreg.KEY_SET_VALUE)
	except OSError:
		return
	try:
		for old in LEGACY_RUN_NAMES:
			try: winreg.DeleteValue(key, old)
			except OSError: pass
		if enable:
			winreg.SetValueEx(key, APP_ID, 0, winreg.REG_SZ, _launch_command())
		else:
			try: winreg.DeleteValue(key, APP_ID)
			except OSError: pass
	finally:
		winreg.CloseKey(key)
