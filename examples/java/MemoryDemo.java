import java.lang.foreign.*;
import java.lang.invoke.MethodHandle;
import java.nio.file.Path;
import java.util.Arrays;
import static java.lang.foreign.ValueLayout.JAVA_LONG;

public class MemoryDemo {
    static MethodHandle bind(SymbolLookup lib, String name, int count) {
        MemoryLayout[] args = new MemoryLayout[count];
        Arrays.fill(args, JAVA_LONG);
        return Linker.nativeLinker().downcallHandle(
            lib.find("rmem_" + name).orElseThrow(),
            FunctionDescriptor.of(JAVA_LONG, args));
    }

    static long check(long result) {
        if (result < 0) throw new IllegalStateException("rmem error " + result);
        return result;
    }

    public static void main(String[] args) throws Throwable {
        try (Arena arena = Arena.ofConfined()) {
            var lib = SymbolLookup.libraryLookup(Path.of(System.getenv("RMEM_LIBRARY")), arena);
            var alloc = bind(lib, "alloc", 1);
            var release = bind(lib, "free", 1);
            var write = bind(lib, "write_u32_le", 3);
            var read = bind(lib, "read_u32_le", 2);
            long h = check((long) alloc.invokeExact(4L));
            try {
                check((long) write.invokeExact(h, 0L, 305419896L));
                long result = check((long) read.invokeExact(h, 0L));
                if (result != 305419896L) throw new AssertionError(result);
                System.out.println(result);
            } finally {
                check((long) release.invokeExact(h));
            }
        }
    }
}
