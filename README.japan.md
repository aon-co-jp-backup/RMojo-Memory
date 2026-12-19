# RMojo-Memory

RMojo-Memoryは、上限付きバイトバッファを提供するRustライブラリです。安定した整数ハンドル形式のC ABIを備え、プログラム間で渡すのはハンドル、オフセット、値、長さだけです。Rustへ呼び出し側の生ポインターを渡しません。pl2plは対応するバッファプログラムを各言語へ変換する際、このABIを共有メモリ操作モデルとして利用します。

## 言語別の接続経路

| 言語 | 接続方法 | 状況 |
|---|---|---|
| Rust | Rust API / C ABI | 実装済み・試験済み |
| Python 3 | `rmem.py` / `ctypes` | 実装済み・試験済み |
| RMojo | 組み込み`rmem`モジュール | 実装済み・試験済み |
| 公式Mojo | `rmem.mojo` / `OwnedDLHandle` | Linux上でModular Mojo 1.3.0を実行確認 |
| C、C++ | `include/rmojo_memory.h` | Linux上で実行確認 |
| VC++ | `include/rmojo_memory.h` | ヘッダーと例あり・MSVC実行は未確認 |
| C#、F# | P/Invoke | Linux上で.NET 8を使って実行確認 |
| PHP | FFI | PHP FFIを有効にして実行確認 |
| Perl | FFI::Platypus | FFI::Platypusを導入して実行確認 |
| Ruby | Fiddle | Linux上で実行確認 |
| COBOL | エクスポートしたCシンボルへのネイティブ`CALL` | Linux上でGnuCOBOLを使って実行確認 |
| Java、Kotlin、Go、Swift、Objective-C、JavaScript、TypeScript、Dart、Julia、R、Lua、Fortran、Zig | JNI/JNA、cgo、Cモジュール、Node addon、FFI、`ccall`、ISO_C_BINDING、C ABI | ABI経路を記載・専用アダプターと実行試験は未完了 |

共有ライブラリを呼び出す各アダプターは同じRust実装を利用します。pl2plのソース間変換範囲は別の、より小さいサブセットです。詳細は[PORTING.md](PORTING.md)を参照してください。バインディングが存在することは、コンパイラーや生成変換コードを試験済みであることを意味しません。

共有ライブラリ試験はWSL Ubuntu 24.04で行いました。公式Mojo 1.3.0から`OwnedDLHandle`でRustの`cdylib`を読み込み、`90`、`-1`、`120`、`305419896`を出力しました。別途、pl2plの2入力マトリクスはPython、Rust、RMojo、C、C++、C#、F#、PHP、Perl、Ruby、GnuCOBOLで実行に成功しました。このマトリクスでは公式Mojoによる生成コードのコンパイルは行っていません。VC++、Java、Go、その他のABI経路は未確認です。

## 操作と上限

- 確保、解放、値での充填、コピー、重複範囲に対応する移動、辞書順のバイト比較、境界検査付き読み出しに対応します。
- 1バッファは最大20,000,000バイト、確保中の合計は最大64 MiB、ハンドルは最大4,096個です。
- `memcpy`は重複範囲を拒否します。重なる可能性がある場合は`memmove`を使います。
- `memcmp`は-1、0、1を返します。負のエラーコードは`include/rmojo_memory.h`に記載しています。
- `MaybeUninit`、生ポインターAPI、`bytemuck`／`zerocopy`の型キャストを、未検査の外部ポインターとして公開しません。初期化済み範囲とエンディアンを明示した直列化を使ってください。
- `finally`やスコープガードを使える言語では、必ず`free`を呼び出してください。

## ビルドと試験

```sh
cargo test --locked
cargo build --release --locked
python -m unittest -v test_memory.py
```

ビルド成果物: Linux/Androidは`target/release/librmojo_memory.so`、macOSは`librmojo_memory.dylib`、Windowsは`rmojo_memory.dll`です。

## READMEの20言語版

このREADMEは20言語で管理します。[English](README.md) · [日本語](README.japan.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Português](README.pt.md) · [Italiano](README.it.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [한국어](README.ko.md) · [Русский](README.ru.md) · [العربية](README.ar.md) · [हिन्दी](README.hi.md) · [Bahasa Indonesia](README.id.md) · [Tiếng Việt](README.vi.md) · [ไทย](README.th.md) · [Türkçe](README.tr.md) · [Polski](README.pl.md) · [Nederlands](README.nl.md) · [বাংলা](README.bn.md)

言語アダプターや変換器を変更する前に、[AGENTS.md](AGENTS.md)、[POLICY.md](POLICY.md)、[PORTING.md](PORTING.md)、[RESUME.md](RESUME.md)を確認してください。
