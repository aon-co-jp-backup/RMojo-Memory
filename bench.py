"""Single-threaded warm-buffer copy. Measures Python-to-Rust calls, not allocation."""
import statistics
import time
import rmem

for n in (64, 65536, 1048576):
    count = min(100000, (128 << 20) // n)
    with rmem.buffer(n) as a, rmem.buffer(n) as b:
        rmem.memset(a, 0, 65, n)
        times = []
        for _ in range(5):
            start = time.perf_counter()
            for i in range(count):
                rmem.memcpy(b, 0, a, 0, n)
            times.append((time.perf_counter() - start) / count)
        assert rmem.memcmp(a, 0, b, 0, n) == 0
        t = statistics.median(times)
        print(n, "bytes", round(t * 1e6, 2), "us/call", round(n / t / 2**20, 1), "MiB/s")
