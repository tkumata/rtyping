# Issue #187 ヘルプダイアログを man ページ形式に変更する

## Status

- Phase: completed
- Approval: Jev 1.14.0 が5項目を承認した。Yes の確率は 0.75 から 0.96 だった。

## Goal

ユーザはヘルプダイアログで、見出しとキー操作を見分けて読める。
狭い端末でも、上下にスクロールして末尾まで読める。

## Scope

- ヘルプの原本、ビルド時の変換、ダイアログの描画とスクロールを変更する。
- README、開発コンテナ、Linux・macOS のテストおよびリリース用 CI を更新する。

## Non-goals

- タイトルメニューとゲームの操作方法の変更。
- 実行時の Pandoc と groff の呼び出し。

## Required Behavior

- `docs/HELP.md` を原本とし、`NAME`、`SYNOPSIS`、`DESCRIPTION`、キー操作、ヒントを記載する。
- Cargo は `build.rs` で Pandoc を実行し、man 形式の出力をメモリ経由で GNU groff に渡す。
- GNU groff は UTF-8 で整形する。Cargo は整形結果を `OUT_DIR/help.txt` に保存し、バイナリに埋め込む。
- `docs/HELP.md` が変わった場合、次のビルドで再変換する。
- コマンドを起動できない場合や変換に失敗した場合、対象のコマンドと失敗理由を報告する。
- 変換時は中間ファイルを作成しない。Git にはヘルプの原本を登録する。
- 描画では groff の太字と下線の SGR を Ratatui の装飾に変換し、行頭の字下げを保つ。
- ダイアログの内側の幅で本文を折り返す。折り返し後の行数と表示できる行数を使ってスクロールの上限を決める。
- `h`、`Esc`、上下キー、`Ctrl+c` の既存の操作を保つ。ヘルプ表示中はタイトルメニューの確定を受け付けない。
- README にビルド依存を記載する。Cargo で検証またはリリースビルドを実行する CI ジョブに依存を追加する。

## Tasks

### Task 1: ヘルプをビルド時に変換する

- Objective: 変換済みのヘルプを実行ファイルに含める。
- Scope: `build.rs`、`docs/HELP.md`、埋め込み用の定数、README、開発コンテナ、GitHub Actions。
- Acceptance Criteria: ローカルビルドで `help.txt` が生成される。原本の変更が次のビルドに反映される。依存の不足や変換失敗時に対象のコマンドと原因が分かる。
- Verification: `make build` を実行する。一時ディレクトリで原本の変更と各コマンドのエラーを確認する。CI の変更は `actionlint` で検証する。
- Result: ビルドと `actionlint` が成功した。一時ディレクトリで原本変更後の再生成と、各コマンドの起動不能時および失敗時の診断を確認した。

### Task 2: ダイアログに装飾とスクロールを適用する

- Objective: 既存のキー操作で装飾済みのヘルプを末尾まで読めるようにする。
- Scope: ヘルプの描画、折り返し、スクロール上限、および関連する現行仕様。
- Acceptance Criteria: 太字、下線、インデントを表示する。狭い端末で折り返し、上下キーで末尾と先頭へ移動できる。既存の開閉と入力制御を保つ。
- Verification: Task 1 の後、描画バッファで装飾と折り返し後の末尾を確認する。Pandoc と groff が `PATH` にない疑似端末でバイナリを起動し、通常幅と狭い幅でキー操作を確認する。`make check` を実行する。
- Result: 描画バッファで太字、下線、折り返し後の末尾を確認した。変換ツールを `PATH` から外し、80 列と 40 列の疑似端末で先頭と末尾への移動、開閉、終了を確認した。整形、Clippy、141 件のテスト、依存関係の検査が成功した。共有キャッシュの書き込み制限により、依存関係の検査は単独で再実行した。

## Open Questions

- なし。GitHub Actions 上での実行は未確認。

## References

- [Issue #187](https://github.com/tkumata/rtyping/issues/187)
- [現行の仕様](../../current/SPECIFICATIONS.md)
