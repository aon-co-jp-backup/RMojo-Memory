# Agent instructions

- Read `POLICY.md` and `PORTING.md` before changing ABI or converter behavior.
- Keep `README.md` and `README.japan.md` equivalent in meaning, examples, commands and supported-status claims.
- Never claim a binding or generated target is tested unless its compiler/runtime was actually run. Label build, conversion, and execution results separately.
- Keep the foreign ABI integer-only. Do not add caller pointers, unchecked buffer views, or a REST service.
- Preserve handle limits, checked ranges, overlap rules, and release behavior in every adapter.
- Test Rust unit tests and Python tests for ABI changes; test each available foreign compiler for its adapter. Record unavailable toolchains.
- Update `RESUME.md` with the revision, completed checks, blockers and next concrete action.

## エージェント向け指示

- ABIや変換動作を変更する前に`POLICY.md`と`PORTING.md`を読む。
- `README.md`と`README.japan.md`は意味、例、コマンド、対応状況を一致させる。
- コンパイラー／ランタイムで実行していないバインディングや生成先を「試験済み」としない。ビルド・変換・実行結果を分けて記録する。
- 外部ABIは整数のみとする。呼び出し側ポインター、未検査バッファビュー、RESTサービスを追加しない。
- ハンドル上限、境界検査、重複コピー規則、解放処理を各アダプターで維持する。
- ABI変更ではRust単体試験とPython試験を実行し、利用可能な各言語コンパイラーでアダプターを試験する。利用できないツールチェーンは記録する。
- リビジョン、完了した試験、障害、次の具体的な作業を`RESUME.md`に更新する。
