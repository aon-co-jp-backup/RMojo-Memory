from rmem import Memory


def main() raises:
    var m = Memory("./target/release/librmojo_memory.so")
    var a = m.alloc(8)
    var b = m.alloc(8)
    _ = m.memset(a, 0, 65, 8)
    _ = m.memcpy(b, 0, a, 0, 8)
    _ = m.memset(b, 0, 90, 1)
    _ = m.memmove(b, 1, b, 0, 7)
    print(m.get(b, 1))
    print(m.memcmp(a, 0, b, 0, 8))
    _ = m.write_u32_le(b, 1, 305419896)
    print(m.get(b, 1))
    print(m.read_u32_le(b, 1))
    _ = m.free(b)
    _ = m.free(a)
