open System
open System.Runtime.InteropServices

[<DllImport("rmojo_memory", CallingConvention = CallingConvention.Cdecl, EntryPoint = "rmem_alloc")>]
extern int64 alloc(int64 size)
[<DllImport("rmojo_memory", CallingConvention = CallingConvention.Cdecl, EntryPoint = "rmem_free")>]
extern int64 freeHandle(int64 handle)
[<DllImport("rmojo_memory", CallingConvention = CallingConvention.Cdecl, EntryPoint = "rmem_get")>]
extern int64 getByte(int64 handle, int64 offset)
[<DllImport("rmojo_memory", CallingConvention = CallingConvention.Cdecl, EntryPoint = "rmem_memset")>]
extern int64 memset(int64 handle, int64 offset, int64 value, int64 count)

let h = alloc 8L
if h < 0L then failwithf "alloc failed: %d" h
try
    let status = memset(h, 0L, 65L, 8L)
    if status < 0L then failwithf "memset failed: %d" status
    printfn "%d" (getByte(h, 0L))
finally
    let status = freeHandle h
    if status < 0L then failwithf "free failed: %d" status
