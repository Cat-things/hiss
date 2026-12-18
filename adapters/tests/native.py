import ctypes
from pathlib import Path

bridge = ctypes.CDLL(str(Path("target/release/hiss_gm.dll").resolve()))
bridge.gm_debugger.restype = ctypes.c_double
bridge.gm_verify.restype = ctypes.c_double
bridge.gm_verify.argtypes = [ctypes.c_char_p] * 3
assert bridge.gm_debugger() == 0
assert bridge.gm_verify(b".", b"missing.json", b"invalid") < 0
