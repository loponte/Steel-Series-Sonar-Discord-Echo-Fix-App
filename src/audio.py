"""Windows Core Audio access (COM via ctypes): finds Sonar/headset render devices
and mutes Discord's audio sessions on them."""

import ctypes, ctypes.wintypes, re, uuid, unicodedata
import psutil

ole32 = ctypes.windll.ole32
ole32.CoInitialize.argtypes  = [ctypes.c_void_p]
ole32.CoInitialize.restype   = ctypes.HRESULT
ole32.CoUninitialize.restype = None
ole32.CoCreateInstance.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_ulong,  ctypes.c_void_p, ctypes.c_void_p]
ole32.CoCreateInstance.restype = ctypes.HRESULT

CLSCTX_ALL = 23

def _guid(s):
	b = uuid.UUID(s).bytes_le
	return (ctypes.c_byte * 16)(*b)

CLSID_MMDeviceEnumerator = _guid("{BCDE0395-E52F-467C-8E3D-C4579291692E}")
IID_IMMDeviceEnumerator  = _guid("{A95664D2-9614-4F35-A746-DE8DB63617E6}")
IID_IMMDeviceCollection  = _guid("{0BD7A1BE-7A1A-44DB-8397-CC5392387B5E}")
IID_IMMDevice            = _guid("{D666063F-1587-4E43-81F1-B948E807363F}")
IID_IAudioSessionManager2   = _guid("{77AA99A0-1BD6-484F-8BC7-2C654C9A9B6F}")
IID_IAudioSessionEnumerator = _guid("{E2F5BB11-0570-40CA-ACDD-3AA01277DEE8}")
IID_IAudioSessionControl2   = _guid("{BFB7FF88-7239-4FC9-8FA2-07C950BE9C6D}")
IID_ISimpleAudioVolume      = _guid("{87CE5498-68D6-44E5-9215-6DA47EF883D8}")
IID_IPropertyStore          = _guid("{886D8EEB-8CF2-4446-8D02-CDBA1DBDCF99}")

# PKEY_Device_FriendlyName  {A45C254E-DF1C-4EFD-8020-67D146A850E0} pid=14
PKEY_FN_GUID = _guid("{A45C254E-DF1C-4EFD-8020-67D146A850E0}")
PKEY_FN_PID  = 14

# VTable index constants (0-based, after QueryInterface/AddRef/Release = 0,1,2)
# IMMDeviceEnumerator
VTBL_Enumerator_EnumAudioEndpoints = 3   # index 3
VTBL_Enumerator_GetDefaultAudioEndpoint = 4

# IMMDeviceCollection
VTBL_Collection_GetCount = 3
VTBL_Collection_Item     = 4

# IMMDevice
VTBL_Device_Activate          = 3
VTBL_Device_OpenPropertyStore = 4
VTBL_Device_GetId             = 5

# IPropertyStore
VTBL_PropStore_GetCount = 3
VTBL_PropStore_GetAt    = 4
VTBL_PropStore_GetValue = 5

# IAudioSessionManager2
VTBL_ASM2_GetSessionEnumerator = 5

# IAudioSessionEnumerator
VTBL_ASE_GetCount   = 3
VTBL_ASE_GetSession = 4

# IAudioSessionControl2
VTBL_ASC2_GetProcessId = 14   # 3(IUnk)+9(ASC)+2 = 14

# ISimpleAudioVolume
VTBL_SAV_SetMasterVolume = 3
VTBL_SAV_GetMasterVolume = 4
VTBL_SAV_SetMute         = 5
VTBL_SAV_GetMute         = 6


def _vtbl_call(com_ptr, index, restype, *argtypes_and_args):
	"""Call a COM vtable method by index."""
	# argtypes_and_args: list of (ctype, value) pairs
	argtypes = [ctypes.c_void_p] + [a[0] for a in argtypes_and_args]
	args     = [com_ptr]         + [a[1] for a in argtypes_and_args]
	vt = ctypes.cast(com_ptr, ctypes.POINTER(ctypes.c_void_p))
	vt = ctypes.cast(vt[0],   ctypes.POINTER(ctypes.c_void_p))
	fn = ctypes.cast(vt[index], ctypes.CFUNCTYPE(restype, *argtypes))
	return fn(*args)


def _qi(com_ptr, iid):
	"""QueryInterface — returns new void* or None."""
	out = ctypes.c_void_p(0)
	hr  = _vtbl_call(com_ptr, 0, ctypes.HRESULT, ((ctypes.c_byte*16), iid), (ctypes.POINTER(ctypes.c_void_p), ctypes.byref(out)))
	return out if (hr == 0 and out) else None


def _release(com_ptr):
	if com_ptr:
		_vtbl_call(com_ptr, 2, ctypes.c_ulong)


def _create_device_enumerator():
	obj = ctypes.c_void_p(0)
	hr  = ole32.CoCreateInstance(
		CLSID_MMDeviceEnumerator, None, CLSCTX_ALL,
		IID_IMMDeviceEnumerator, ctypes.byref(obj))
	return obj if hr == 0 else None


def _enum_audio_endpoints(enumerator, data_flow: int = 2):
	"""Returns IMMDeviceCollection* or None. data_flow: 0=render,1=capture,2=all; stateMask=1(active)"""
	col = ctypes.c_void_p(0)
	# HRESULT EnumAudioEndpoints(EDataFlow, DWORD, IMMDeviceCollection**)
	vt  = ctypes.cast(enumerator, ctypes.POINTER(ctypes.c_void_p))
	vt  = ctypes.cast(vt[0],      ctypes.POINTER(ctypes.c_void_p))
	fn  = ctypes.cast(vt[VTBL_Enumerator_EnumAudioEndpoints], ctypes.CFUNCTYPE(ctypes.HRESULT, ctypes.c_void_p, ctypes.c_uint, ctypes.c_uint, ctypes.POINTER(ctypes.c_void_p)))
	hr  = fn(enumerator, data_flow, 1, ctypes.byref(col))
	return col if hr == 0 else None


def _collection_get_count(col):
	n = ctypes.c_uint(0)
	vt = ctypes.cast(col, ctypes.POINTER(ctypes.c_void_p))
	vt = ctypes.cast(vt[0], ctypes.POINTER(ctypes.c_void_p))
	fn = ctypes.cast(vt[VTBL_Collection_GetCount], ctypes.CFUNCTYPE(ctypes.HRESULT, ctypes.c_void_p, ctypes.POINTER(ctypes.c_uint)))
	fn(col, ctypes.byref(n))
	return n.value


def _collection_item(col, i):
	dev = ctypes.c_void_p(0)
	vt  = ctypes.cast(col, ctypes.POINTER(ctypes.c_void_p))
	vt  = ctypes.cast(vt[0], ctypes.POINTER(ctypes.c_void_p))
	fn  = ctypes.cast(vt[VTBL_Collection_Item], ctypes.CFUNCTYPE(ctypes.HRESULT, ctypes.c_void_p, ctypes.c_uint, ctypes.POINTER(ctypes.c_void_p)))
	hr  = fn(col, i, ctypes.byref(dev))
	return dev if hr == 0 else None


def _device_open_property_store(dev):
	ps = ctypes.c_void_p(0)
	vt = ctypes.cast(dev, ctypes.POINTER(ctypes.c_void_p))
	vt = ctypes.cast(vt[0], ctypes.POINTER(ctypes.c_void_p))
	fn = ctypes.cast(vt[VTBL_Device_OpenPropertyStore], ctypes.CFUNCTYPE(ctypes.HRESULT, ctypes.c_void_p, ctypes.c_uint, ctypes.POINTER(ctypes.c_void_p)))
	hr = fn(dev, 0, ctypes.byref(ps))
	return ps if hr == 0 else None


class PROPVARIANT(ctypes.Structure):
	# Simplified: vt=VT_LPWSTR(31), padding, then pointer to wchar string
	_fields_ = [
		("vt",       ctypes.c_ushort),
		("pad1",     ctypes.c_ushort),
		("pad2",     ctypes.c_ushort),
		("pad3",     ctypes.c_ushort),
		("pwszVal",  ctypes.c_wchar_p),
	]


class PROPERTYKEY(ctypes.Structure):
	_fields_ = [("fmtid", ctypes.c_byte * 16), ("pid",   ctypes.c_ulong)]


def _get_device_friendly_name(dev):
	ps = _device_open_property_store(dev)
	if not ps:
		return ""
	try:
		key = PROPERTYKEY()
		key.fmtid = PKEY_FN_GUID
		key.pid   = PKEY_FN_PID
		pv = PROPVARIANT()
		vt = ctypes.cast(ps, ctypes.POINTER(ctypes.c_void_p))
		vt = ctypes.cast(vt[0], ctypes.POINTER(ctypes.c_void_p))
		fn = ctypes.cast(vt[VTBL_PropStore_GetValue], ctypes.CFUNCTYPE(ctypes.HRESULT, ctypes.c_void_p, ctypes.POINTER(PROPERTYKEY), ctypes.POINTER(PROPVARIANT)))
		hr = fn(ps, ctypes.byref(key), ctypes.byref(pv))
		if hr == 0 and pv.vt == 31:   # VT_LPWSTR
			return pv.pwszVal or ""
		return ""
	except Exception:
		return ""
	finally:
		_release(ps)


def _get_device_id(dev):
	"""Return device ID string (if available)."""
	try:
		buf = ctypes.c_wchar_p()
		vt = ctypes.cast(dev, ctypes.POINTER(ctypes.c_void_p))
		vt = ctypes.cast(vt[0], ctypes.POINTER(ctypes.c_void_p))
		fn = ctypes.cast(vt[VTBL_Device_GetId], ctypes.CFUNCTYPE(ctypes.HRESULT, ctypes.c_void_p, ctypes.POINTER(ctypes.c_wchar_p)))
		hr = fn(dev, ctypes.byref(buf))
		if hr == 0 and buf.value:
			val = buf.value
			try:
				ole32.CoTaskMemFree(buf)
			except Exception:
				pass
			return val
	except Exception:
		pass
	return ""


def _normalize_text(s: str) -> str:
	"""Normalize a device name: remove diacritics, lower-case and keep alnum+space."""
	if not s:
		return ""
	s = unicodedata.normalize('NFKD', s)
	s = ''.join(ch for ch in s if not unicodedata.combining(ch))
	s = s.lower()
	s = ''.join(ch if (ch.isalnum() or ch.isspace()) else ' ' for ch in s)
	parts = [p for p in s.split() if p]
	return ' '.join(parts)


def _device_activate_session_manager(dev):
	mgr = ctypes.c_void_p(0)
	vt  = ctypes.cast(dev, ctypes.POINTER(ctypes.c_void_p))
	vt  = ctypes.cast(vt[0], ctypes.POINTER(ctypes.c_void_p))
	fn  = ctypes.cast(vt[VTBL_Device_Activate], ctypes.CFUNCTYPE(ctypes.HRESULT, ctypes.c_void_p, ctypes.c_byte * 16, ctypes.c_uint, ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)))
	hr  = fn(dev, IID_IAudioSessionManager2, CLSCTX_ALL, None, ctypes.byref(mgr))
	return mgr if hr == 0 else None


def _get_session_enumerator(mgr):
	se = ctypes.c_void_p(0)
	vt = ctypes.cast(mgr, ctypes.POINTER(ctypes.c_void_p))
	vt = ctypes.cast(vt[0], ctypes.POINTER(ctypes.c_void_p))
	fn = ctypes.cast(vt[VTBL_ASM2_GetSessionEnumerator], ctypes.CFUNCTYPE(ctypes.HRESULT, ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)))
	hr = fn(mgr, ctypes.byref(se))
	return se if hr == 0 else None


def _session_enum_count(se):
	n  = ctypes.c_int(0)
	vt = ctypes.cast(se, ctypes.POINTER(ctypes.c_void_p))
	vt = ctypes.cast(vt[0], ctypes.POINTER(ctypes.c_void_p))
	fn = ctypes.cast(vt[VTBL_ASE_GetCount], ctypes.CFUNCTYPE(ctypes.HRESULT, ctypes.c_void_p, ctypes.POINTER(ctypes.c_int)))
	fn(se, ctypes.byref(n))
	return n.value


def _session_enum_get(se, i):
	ctrl = ctypes.c_void_p(0)
	vt   = ctypes.cast(se, ctypes.POINTER(ctypes.c_void_p))
	vt   = ctypes.cast(vt[0], ctypes.POINTER(ctypes.c_void_p))
	fn   = ctypes.cast(vt[VTBL_ASE_GetSession], ctypes.CFUNCTYPE(ctypes.HRESULT, ctypes.c_void_p, ctypes.c_int, ctypes.POINTER(ctypes.c_void_p)))
	hr   = fn(se, i, ctypes.byref(ctrl))
	return ctrl if hr == 0 else None


def _get_session_pid(ctrl):
	ctrl2 = _qi(ctrl, IID_IAudioSessionControl2)
	if not ctrl2:
		return 0
	try:
		pid = ctypes.c_uint(0)
		vt  = ctypes.cast(ctrl2, ctypes.POINTER(ctypes.c_void_p))
		vt  = ctypes.cast(vt[0], ctypes.POINTER(ctypes.c_void_p))
		fn  = ctypes.cast(vt[VTBL_ASC2_GetProcessId],
						  ctypes.CFUNCTYPE(ctypes.HRESULT, ctypes.c_void_p,
										   ctypes.POINTER(ctypes.c_uint)))
		fn(ctrl2, ctypes.byref(pid))
		return pid.value
	finally:
		_release(ctrl2)


def _set_session_mute(ctrl, mute: bool):
	vol = _qi(ctrl, IID_ISimpleAudioVolume)
	if not vol:
		return False
	try:
		vt = ctypes.cast(vol, ctypes.POINTER(ctypes.c_void_p))
		vt = ctypes.cast(vt[0], ctypes.POINTER(ctypes.c_void_p))
		fn = ctypes.cast(vt[VTBL_SAV_SetMute],
						 ctypes.CFUNCTYPE(ctypes.HRESULT, ctypes.c_void_p,
										  ctypes.c_bool, ctypes.c_void_p))
		hr = fn(vol, mute, None)
		return hr == 0
	finally:
		_release(vol)


def _get_session_mute(ctrl):
	vol = _qi(ctrl, IID_ISimpleAudioVolume)
	if not vol:
		return False
	try:
		m  = ctypes.c_bool(False)
		vt = ctypes.cast(vol, ctypes.POINTER(ctypes.c_void_p))
		vt = ctypes.cast(vt[0], ctypes.POINTER(ctypes.c_void_p))
		fn = ctypes.cast(vt[VTBL_SAV_GetMute],
						 ctypes.CFUNCTYPE(ctypes.HRESULT, ctypes.c_void_p,
										  ctypes.POINTER(ctypes.c_bool)))
		fn(vol, ctypes.byref(m))
		return m.value
	finally:
		_release(vol)


# Render devices that belong to each protection mode (matched on the normalized name).
MODE_KEYWORDS = {
	"microphone": ["sonar microphone", "sonar chat"],
	"headset":    ["arctis", "sonar gaming", "sonar media", "sonar aux"],
}
MODES = ("microphone", "headset", "both")


def _keywords_for(mode: str) -> list:
	if mode == "both":
		return MODE_KEYWORDS["microphone"] + MODE_KEYWORDS["headset"]
	return MODE_KEYWORDS.get(mode, [])


def _is_target_device(name: str, mode: str = "both") -> bool:
	"""True if `name` is one of the devices covered by `mode`."""
	n = _normalize_text(name or "")
	return bool(n) and any(k in n for k in _keywords_for(mode))


_DISCORD_EXE = re.compile(r"^discord(ptb|canary|development)?\.exe$", re.I)


def _discord_pids() -> set:
	pids = set()
	for p in psutil.process_iter(["pid", "name"]):
		try:
			if _DISCORD_EXE.match(p.info["name"] or ""):
				pids.add(p.info["pid"])
		except Exception:
			pass
	return pids


def _iter_all_devices(data_flow: int = 2):
	"""Yield (device_ptr, friendly_name).

	`data_flow` follows IMMDeviceEnumerator::EnumAudioEndpoints: 0=render,1=capture,2=all
	Caller must _release each device.
	"""
	enum = _create_device_enumerator()
	if not enum:
		return
	try:
		col = _enum_audio_endpoints(enum, data_flow)
		if not col:
			return
		try:
			n = _collection_get_count(col)
			for i in range(n):
				dev = _collection_item(col, i)
				if dev:
					fname = _get_device_friendly_name(dev)
					yield dev, fname
		finally:
			_release(col)
	finally:
		_release(enum)


def mute_discord_in_sonar(mute: bool, mode: str = "both") -> int:
	pids = _discord_pids()
	if not pids:
		return 0
	total = 0
	# iterate only render (output) devices so we mute output sessions only
	for dev, fname in _iter_all_devices(data_flow=0):
		try:
			if not _is_target_device(fname, mode):
				continue
			mgr = _device_activate_session_manager(dev)
			if not mgr:
				continue
			try:
				se = _get_session_enumerator(mgr)
				if not se:
					continue
				try:
					for i in range(_session_enum_count(se)):
						ctrl = _session_enum_get(se, i)
						if not ctrl:
							continue
						try:
							if _get_session_pid(ctrl) in pids:
								_set_session_mute(ctrl, mute)
								total += 1
						finally:
							_release(ctrl)
				finally:
					_release(se)
			finally:
				_release(mgr)
		finally:
			_release(dev)
	return total

def unmute_discord_all():
	mute_discord_in_sonar(False, "both")


def run_diagnostics(emit, mode: str = "both") -> None:
	"""Inspect devices/sessions and try one mute pass.

	`emit(key, **params)` receives log events; the UI translates the keys.
	Raw lines (device names, sessions) use the key "raw".
	"""
	ole32.CoInitialize(None)
	try:
		pids = _discord_pids()
		if not pids:
			emit("diag_no_discord"); return
		emit("diag_discord", pids=", ".join(str(p) for p in sorted(pids)))

		enum = _create_device_enumerator()
		if not enum:
			emit("diag_enum_fail"); return
		targets = []
		try:
			col = _enum_audio_endpoints(enum, 0)
			if not col:
				emit("diag_enum_fail"); return
			try:
				for i in range(_collection_get_count(col)):
					dev = _collection_item(col, i)
					if not dev:
						continue
					fname = _get_device_friendly_name(dev)
					is_t = _is_target_device(fname, mode)
					emit("raw", text=f"{'>>' if is_t else '  '} {fname}")
					if is_t:
						targets.append((dev, fname))
					else:
						_release(dev)
			finally:
				_release(col)
		finally:
			_release(enum)

		if not targets:
			emit("diag_no_devices"); return
		emit("diag_devices", n=len(targets))

		for dev, fname in targets:
			try:
				mgr = _device_activate_session_manager(dev)
				se = _get_session_enumerator(mgr) if mgr else None
				if not se:
					if mgr: _release(mgr)
					continue
				try:
					for i in range(_session_enum_count(se)):
						ctrl = _session_enum_get(se, i)
						if not ctrl:
							continue
						try:
							pid = _get_session_pid(ctrl)
							try:    pname = psutil.Process(pid).name()
							except Exception: pname = f"PID {pid}"
							tag = "DISCORD " if pid in pids else ""
							st  = "muted" if _get_session_mute(ctrl) else "active"
							emit("raw", text=f"   [{fname}] {tag}{pname} ({st})")
						finally:
							_release(ctrl)
				finally:
					_release(se); _release(mgr)
			finally:
				_release(dev)

		n = mute_discord_in_sonar(True, mode)
		emit("diag_muted" if n else "diag_none_muted", n=n)
	finally:
		ole32.CoUninitialize()
