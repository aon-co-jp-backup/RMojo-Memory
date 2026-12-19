"""Integer-only interface to the Rust rmojo_memory shared library."""
from std.ffi import OwnedDLHandle


struct Memory:
    var lib: OwnedDLHandle

    def __init__(out self, path: String) raises:
        self.lib = OwnedDLHandle(path)

    def alloc(self, n: Int64) raises -> Int64:
        var result = self.lib.call["rmem_alloc", Int64](n)
        if result < -1:
            raise Error("rmem.alloc failed: " + String(result))
        return result

    def free(self, handle: Int64) raises -> Int64:
        var result = self.lib.call["rmem_free", Int64](handle)
        if result < -1:
            raise Error("rmem.free failed: " + String(result))
        return result

    def get(self, handle: Int64, offset: Int64) raises -> Int64:
        var result = self.lib.call["rmem_get", Int64](handle, offset)
        if result < -1:
            raise Error("rmem.get failed: " + String(result))
        return result

    def write_u32_le(self, handle: Int64, offset: Int64, value: Int64) raises -> Int64:
        var result = self.lib.call["rmem_write_u32_le", Int64](handle, offset, value)
        if result < -1:
            raise Error("rmem.write_u32_le failed: " + String(result))
        return result

    def read_u32_le(self, handle: Int64, offset: Int64) raises -> Int64:
        var result = self.lib.call["rmem_read_u32_le", Int64](handle, offset)
        if result < -1:
            raise Error("rmem.read_u32_le failed: " + String(result))
        return result

    def memset(self, dest: Int64, offset: Int64, value: Int64, n: Int64) raises -> Int64:
        var result = self.lib.call["rmem_memset", Int64](dest, offset, value, n)
        if result < -1:
            raise Error("rmem.memset failed: " + String(result))
        return result

    def memcpy(self, dest: Int64, offset: Int64, src: Int64, start: Int64, n: Int64) raises -> Int64:
        var result = self.lib.call["rmem_memcpy", Int64](dest, offset, src, start, n)
        if result < -1:
            raise Error("rmem.memcpy failed: " + String(result))
        return result

    def memmove(self, dest: Int64, offset: Int64, src: Int64, start: Int64, n: Int64) raises -> Int64:
        var result = self.lib.call["rmem_memmove", Int64](dest, offset, src, start, n)
        if result < -1:
            raise Error("rmem.memmove failed: " + String(result))
        return result

    def memcmp(self, dest: Int64, offset: Int64, src: Int64, start: Int64, n: Int64) raises -> Int64:
        var result = self.lib.call["rmem_memcmp", Int64](dest, offset, src, start, n)
        if result < -1:
            raise Error("rmem.memcmp failed: " + String(result))
        return result

