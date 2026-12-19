# RMojo-Memory

**English.** Safe bounded Rust byte buffers callable from Python 3, official Mojo and RMojo. The C ABI exchanges integer handles only and never accepts caller pointers.

**日本語。** Python 3、公式Mojo、RMojoから利用できる、安全性と容量を制限したRust製バイトバッファです。C ABIは整数ハンドルのみを受け取り、呼び出し側のポインターを受け取りません。

## Languages / 対応言語

| Language | Interface | 言語 | 接続方法 |
|---|---|---|---|
| Rust | Native API / C ABI | Python 3 | rmem.py |
| Mojo | rmem.mojo | RMojo | built-in import rmem |
| C | C ABI | C++ | C ABI |
| C# | P/Invoke adapter | F# | P/Invoke adapter |
| Java | JNA/JNI adapter | Kotlin | JNA/JNI adapter |
| Go | cgo adapter | Ruby | FFI adapter |
| PHP | FFI adapter | Perl | FFI adapter |
| Swift | C module | Objective-C | C module |
| JavaScript | Node addon | TypeScript | Node addon |
| Dart | FFI | Julia | ccall |
| R | .C / Rcpp adapter | Lua | LuaJIT FFI |
| Fortran | ISO_C_BINDING | Zig | C ABI |

Rust, Python, Mojo and RMojo adapters are implemented. The other entries describe available ABI approaches and still need dedicated adapters and tests. / Rust、Python、Mojo、RMojoの接続は実装済みです。その他はABIを介した接続案で、専用アダプターと試験が必要です。

## Operations / 操作

- Allocate zeroed buffers, set, copy, move overlapping regions, compare bytes, read bytes and free handles.
- Per buffer limit 20 MB, total live memory 64 MiB, maximum 4096 handles.
- memcpy rejects overlapping regions. Use memmove for overlap.
- No uninitialized memory or raw caller pointers cross the ABI.
- memcmp returns -1, 0 or 1. Errors return a negative status.
- Python context manager releases handles on exceptions.

- ゼロ初期化、設定、コピー、重複を許す移動、バイト比較、読み出し、解放に対応します。
- 1バッファ上限20 MB、同時確保64 MiB、最大4096ハンドルです。
- memcpyは重複範囲を拒否します。重複時はmemmoveを使用します。
- 未初期化領域や呼び出し側の生ポインターをABI越しに公開しません。
- memcmpは-1、0、1を返します。エラーは負の状態値です。
- Pythonのコンテキストマネージャーで例外時も解放します。

## Build / ビルド

    cargo test --locked
    cargo build --release --locked
    python -m unittest -v test_memory.py

[Porting and security](docs/PORTING.md) · [Policy](docs/POLICY.md) · [Resume](docs/RESUME.md)
