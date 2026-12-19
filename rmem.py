"""Native rmem helpers for Python 3. Only load libraries you trust."""
from contextlib import contextmanager
from ctypes import CDLL, c_int64
from pathlib import Path
import sys
import os

_name = {"win32": "rmojo_memory.dll", "darwin": "librmojo_memory.dylib"}.get(
    sys.platform, "librmojo_memory.so"
)
_root = Path(__file__).resolve().parent
_override = os.environ.get("RMEM_LIBRARY")
_path = Path(_override).expanduser() if _override else _root / _name
if not _override and not _path.exists():
    _path = _root / "target" / "release" / _name
_lib = CDLL(str(_path))
for _op, _argc in {"alloc": 1, "free": 1, "get": 2, "memset": 4,
                   "memcpy": 5, "memmove": 5, "memcmp": 5,
                   "write_u32_le": 3, "read_u32_le": 2}.items():
    _fn = getattr(_lib, "rmem_" + _op)
    _fn.argtypes = [c_int64] * _argc
    _fn.restype = c_int64


def _call(op, *args):
    for arg in args:
        if type(arg) is not int or not -(1 << 63) <= arg < (1 << 63):
            raise ValueError("expected signed 64-bit integer")
    result = getattr(_lib, "rmem_" + op)(*args)
    if result == -5:
        raise MemoryError("buffer limit exceeded")
    if result < -1:
        raise ValueError(f"{op} failed ({result})")
    return result


def alloc(n):
    return _call("alloc", n)


def free(handle):
    _call("free", handle)


def get(handle, offset):
    return _call("get", handle, offset)


def write_u32_le(handle, offset, value):
    _call("write_u32_le", handle, offset, value)


def read_u32_le(handle, offset):
    return _call("read_u32_le", handle, offset)


def memset(dest, offset, value, n):
    _call("memset", dest, offset, value, n)


def memcpy(dest, offset, src, start, n):
    _call("memcpy", dest, offset, src, start, n)


def memmove(dest, offset, src, start, n):
    _call("memmove", dest, offset, src, start, n)


def memcmp(dest, offset, src, start, n):
    return _call("memcmp", dest, offset, src, start, n)


@contextmanager
def buffer(size):
    """Release the handle on normal return and exceptions."""
    handle = alloc(size)
    try:
        yield handle
    finally:
        free(handle)
