import unittest
import rmem as m


class MemoryTest(unittest.TestCase):
    def test_abi(self):
        a = m.alloc(8)
        self.addCleanup(m.free, a)
        b = m.alloc(8)
        self.addCleanup(m.free, b)
        m.memset(a, 0, 65, 8)
        m.memcpy(b, 0, a, 0, 8)
        m.memset(b, 0, 90, 1)
        with self.assertRaises(ValueError):
            m.memcpy(b, 1, b, 0, 7)
        self.assertEqual(m.get(b, 1), 65)
        m.memmove(b, 1, b, 0, 7)
        self.assertEqual(m.get(b, 1), 90)
        self.assertEqual(m.memcmp(a, 0, b, 0, 8), -1)
        self.assertEqual(m.memcmp(b, 0, a, 0, 8), 1)
        self.assertEqual(m.memcmp(a, 8, b, 8, 0), 0)
        m.write_u32_le(a, 0, 0x12345678)
        self.assertEqual(m.read_u32_le(a, 0), 0x12345678)
        with self.assertRaises(ValueError):
            m.write_u32_le(a, 5, 1)
        with self.assertRaises(ValueError):
            m.read_u32_le(a, 5)

    def test_cleanup(self):
        with self.assertRaises(RuntimeError):
            with m.buffer(1) as handle:
                raise RuntimeError()
        with self.assertRaises(ValueError):
            m.get(handle, 0)

    def test_bounds(self):
        a = m.alloc(1)
        try:
            for i in (-1, 1, 2**64, 1.5, True):
                with self.assertRaises(ValueError):
                    m.get(a, i)
        finally:
            m.free(a)
        with self.assertRaises(ValueError):
            m.get(a, 0)


if __name__ == "__main__":
    unittest.main()
