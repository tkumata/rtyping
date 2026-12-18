# Issue #195 API Key の持ち方を変更

## Status

- Phase: completed
- Approval: Jev 1.14.0 (Noul 0.77)

## Goal

Groq の API Key を環境変数だけから取得する。

## Scope

設定の保存と復元、設定画面、メニュー、Groq 通信、テスト、利用手順を更新する。

## Non-goals

既存のファイルを自動削除しない。Local と Rhythm の動作は変えない。

## Required Behavior

- Groq の設定欄は Model だけとし、最初に選択する。
- GROQ_API_KEY と Model がともに空白以外の文字を含む場合だけ、Groq を表示する。
- Groq の送信先を <https://api.groq.com/openai/v1/chat/completions> に固定する。
- 環境変数の値を Bearer 認証に使う。設定画面や保存データに鍵を含めない。

## Task 1: 設定と画面を変更する

- Objective: URL と API Key の入力と保存を廃止する。
- Scope: 設定型、保存処理、暗号化専用の依存、Config の描画と操作。
- Acceptance Criteria: 旧設定のモデルとゲーム設定を復元する。
  旧 URL と鍵を無視し、次回保存時に除く。config.key は読み書きしない。
- Verification: 旧設定の再保存、入力欄の巡回、カーソル、描画をテストする。

## Task 2: Groq の利用条件と通信を変更する

- Objective: 環境変数と固定の送信先を使用する。
- Scope: メニュー、生成処理、README、Help、現行仕様。
- Acceptance Criteria: 鍵が未設定または空白なら Groq を非表示にする。
  設定不足の生成要求は通信前にエラーを返す。
- Verification: ダミーの鍵でメニューと HTTP 要求を検証する。
  実際の Groq には送信しない。make check を実行する。

## 検証結果

- ビルド、書式検査、Clippy、136 件のテストが成功した。
- 依存関係の検査はロックの取得に失敗したため、単独で再実行した。
  重複バージョンの警告が出たが、検査は成功した。
- 疑似端末で鍵の未設定、空白、モデルの未設定、両方の設定を確認した。
  モデルの編集後に保存し、旧 URL と鍵が残らないことを確認した。
- Groq の通信はローカルの模擬サーバーで確認した。

## References

- [Issue #195](https://github.com/tkumata/rtyping/issues/195)
- [Groq API](https://console.groq.com/docs/api-reference)
