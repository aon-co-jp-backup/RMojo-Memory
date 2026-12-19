using System;
using System.Runtime.InteropServices;

internal static class RMem
{
    private const string Library = "rmojo_memory";
    [DllImport(Library, CallingConvention = CallingConvention.Cdecl, EntryPoint = "rmem_alloc")] internal static extern long Alloc(long size);
    [DllImport(Library, CallingConvention = CallingConvention.Cdecl, EntryPoint = "rmem_free")] internal static extern long Free(long handle);
    [DllImport(Library, CallingConvention = CallingConvention.Cdecl, EntryPoint = "rmem_get")] internal static extern long Get(long handle, long offset);
    [DllImport(Library, CallingConvention = CallingConvention.Cdecl, EntryPoint = "rmem_memset")] internal static extern long Memset(long handle, long offset, long value, long count);
}

internal static class Program
{
    private static void Check(long status) { if (status < 0) throw new InvalidOperationException($"rmem error {status}"); }
    private static int Main()
    {
        long h = RMem.Alloc(8);
        if (h < 0) return 1;
        try { Check(RMem.Memset(h, 0, 65, 8)); Console.WriteLine(RMem.Get(h, 0)); return 0; }
        finally { Check(RMem.Free(h)); }
    }
}
