# RMojo-Memory

RMojo-Memory is a bounded Rust byte-buffer library with a stable, integer-handle C ABI. Programs exchange handles, offsets, values and lengths; they never pass raw caller pointers to Rust. pl2pl uses this ABI as the shared memory-operation model when lowering supported buffer programs between languages.

## Language routes

| Language | Binding path | Status |
|---|---|---|
| Rust | Native Rust API and C ABI | Implemented; tested |
| Python 3 | `rmem.py` / `ctypes` | Implemented; tested |
| RMojo | Built-in `rmem` module | Implemented; tested |
| Official Mojo | `rmem.mojo` / `OwnedDLHandle` | Executed with Modular Mojo 1.3.0 on Linux |
| C, C++ | `include/rmojo_memory.h` | Executed on Linux |
| VC++ | `include/rmojo_memory.h` | Header and example; MSVC runtime not verified |
| C# and F# | P/Invoke | Executed with .NET 8 on Linux |
| PHP | FFI | Executed with PHP FFI enabled |
| Perl | FFI::Platypus | Executed with FFI::Platypus installed |
| Ruby | Fiddle | Executed on Linux |
| COBOL | native `CALL` to exported C symbols | Executed with GnuCOBOL on Linux |
| Java, Kotlin, Go, Swift, Objective-C, JavaScript, TypeScript, Dart, Julia, R, Lua, Fortran, Zig | JNI/JNA, cgo, C module, Node addon, FFI, `ccall`, ISO_C_BINDING or C ABI | ABI routes documented; adapters and runtime tests remain |

Adapters that call the shared library use the same Rust implementation. pl2pl's source-to-source conversion support is a separate, smaller subset; see [PORTING.md](PORTING.md). A binding existing does not imply that its compiler or generated converter output has been tested.

The shared-library smoke test ran in WSL Ubuntu 24.04. Official Mojo 1.3.0 loaded the Rust `cdylib` through `OwnedDLHandle` and printed `90`, `-1`, `120`, and `305419896`. Separately, the pl2pl two-input matrix executed successfully through Python, Rust, RMojo, C, C++, C#, F#, PHP, Perl, Ruby, and GnuCOBOL. That matrix did not compile generated source with official Mojo. VC++, Java, Go and the other listed ABI routes remain unverified.

## Operations and limits

- Allocate, free, fill, copy, overlap-safe move, lexicographic byte comparison and checked byte reads.
- Each buffer is at most 20,000,000 bytes; all live buffers total at most 64 MiB; at most 4,096 handles.
- `memcpy` rejects overlapping regions. Use `memmove` when regions can overlap.
- `memcmp` returns -1, 0 or 1; negative error codes are documented in `include/rmojo_memory.h`.
- `MaybeUninit`, raw-pointer APIs, `bytemuck` and `zerocopy` type casts are not exposed as unchecked foreign pointers. Use explicit initialized byte ranges and endian-aware serialization.
- Call `free` in a `finally`/scope guard when a language supports it.

## Build and test

```sh
cargo test --locked
cargo build --release --locked
python -m unittest -v test_memory.py
```

Build output: `target/release/librmojo_memory.so` (Linux/Android), `librmojo_memory.dylib` (macOS) or `rmojo_memory.dll` (Windows).

## README translations

This README is maintained in 20 languages: [English](README.md), [日本語](README.japan.md), [Español](README.es.md), [Français](README.fr.md), [Deutsch](README.de.md), [Português](README.pt.md), [Italiano](README.it.md), [简体中文](README.zh-CN.md), [繁體中文](README.zh-TW.md), [한국어](README.ko.md), [Русский](README.ru.md), [العربية](README.ar.md), [हिन्दी](README.hi.md), [Bahasa Indonesia](README.id.md), [Tiếng Việt](README.vi.md), [ไทย](README.th.md), [Türkçe](README.tr.md), [Polski](README.pl.md), [Nederlands](README.nl.md), [বাংলা](README.bn.md).

See [AGENTS.md](AGENTS.md), [POLICY.md](POLICY.md), [PORTING.md](PORTING.md) and [RESUME.md](RESUME.md) before extending bindings or converters.
