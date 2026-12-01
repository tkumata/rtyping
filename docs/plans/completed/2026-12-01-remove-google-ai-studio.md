# Issue #175 Google AI Studio の廃止

## Status

- Phase: completed
- Approval: approved

## Goal

無料利用時の使用量とモデルに制約がある Google AI Studio を、rtyping の文章生成元から外す。
文章生成元は `Local` と `GroqCloud` の2種類とする。

## Scope

- タイトルメニュー、Config、Loading、Typing の Google AI Studio 専用表示を削除する。
- Google AI Studio 専用の入力処理、設定、API 通信、レスポンス解析を削除する。
- 旧設定の読み込みと次回保存の動作を検証する。
- 承認後、README、Help、現行の要件・仕様・設計を更新する。

## Non-goals

- 他の文章生成元の追加。
- 履歴ファイルの移行と書き換え。
- ユーザの Google AI Studio アカウントや API キーの失効操作。

## Required Behavior

- タイトルメニューから `Start Game via Google AI Studio` を削除する。
- `Start Game via GroqCloud` は `API URL`、`API Key`、`Model` がすべて空でない場合だけ表示する。
- `Start Game`、`Practice Mode`、`Start Game with Rhythm` は `Local` 生成を使う。
- Config の青枠付きブロックは `Groq` と `Game Settings` の2つとする。最初の選択項目は Groq の `API URL` とする。
- Groq の API キーは Config 上でマスクし、設定ファイルに暗号化して保存する。
- 起動時は旧 `config.json` の `google` を無視し、`groq` と `game` を読み込む。
- 起動時の設定読み込みは `config.json` を書き換えない。次回の Config 保存時に `google` を除いた内容を書き込む。
- Google AI Studio でプレイした過去の履歴も、Stats の集計対象とする。

## Tasks

### Task 1: Google AI Studio のサポートを廃止する

- Objective: Google AI Studio への導線と通信を削除する。既存ユーザは Groq とゲームの設定、および履歴を引き続き使える。
- Scope: `src/domain/config.rs`、`src/config/`、`src/presentation/ui/`、`src/runtime/input/`、`src/usecase/generate_sentence/`、関連テスト、README、Help、現行文書。
- Acceptance Criteria:
  - タイトルメニューと Config に Google AI Studio が表示されない。Google AI Studio を選択する処理と、専用 API に接続する処理がない。
  - Config の先頭は Groq の `API URL` で、キーボードで全項目に移動できる。Groq の API キーはマスクされる。
  - 旧 `config.json` から Groq の API キーとゲーム設定を復元できる。Config 保存後のファイルには `google` がなく、Groq とゲームの設定を再読込できる。
  - Google AI Studio でプレイした過去の履歴を集計できる。Local の各開始メニューと、設定済みの GroqCloud からプレイを開始できる。
- Verification:
  - 旧設定形式のテストデータで、起動時の設定ファイルの内容、Groq のキー復元、保存後の JSON、再読込を確認する。
  - 入力遷移と描画バッファのテストで、タイトルメニュー、Config の選択順、API キーのマスク、Local と GroqCloud の開始操作を確認する。Groq の通信はローカルのテスト用 HTTP サーバで確認する。
  - 旧生成元名を含む履歴で、読み込みと Stats の集計を確認する。
  - 本番の入力・描画・生成処理と公開文書を検索し、Google AI Studio 専用の処理と利用案内が削除されたことを確認する。
  - `make check` と `make build` を実行する。
- Result:
  - `make check` の全133テストと `make build` に合格した。
  - 旧設定の復元と再保存、旧履歴の集計、Config の選択順とキーのマスクを確認した。
  - Local と GroqCloud の開始操作を確認した。Groq の通信はローカルの HTTP サーバで検証した。
  - README から Google AI Studio が写った3枚の画像の掲載を外した。

## Open Questions

- なし。

## References

- [Issue #175](https://github.com/tkumata/rtyping/issues/175)
- [現行の要件](../../current/REQUIREMENTS.md)
- [現行の仕様](../../current/SPECIFICATIONS.md)
- [現行の設計](../../current/DESIGN.md)
