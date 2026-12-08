# 設計 (Design)

## 1. 設計概要

`rtyping` は Rust 製の TUI アプリである。入力判定、計測、集計を端末描画やファイル操作から分ける。
画面をまたぐ状態遷移と I/O の呼び出し順序はランタイムが管理する。

## 2. アーキテクチャ

- `main` は起動時の設定と履歴の読み込み、端末と音声の初期化、終了時の端末復元を担当する。
- `runtime` は端末イベント、経過時間、出題文の生成結果を処理する。
- `presentation` は画面状態、描画、音声を担当する。
- `usecase` は出題文生成、WPM、正確率、履歴集計を担当する。
- `domain` は設定、履歴、通常入力とリズム入力のデータと規則を持つ。
- `config` は設定、暗号鍵、履歴のファイル I/O を担当する。

## 3. コンポーネント設計

### `runtime::run_app`

#### 責務

イベントループを実行し、画面の状態遷移を制御する。

#### 入力

端末イベント、経過時間、生成結果。

#### 出力

画面更新、保存、音声の指示。

#### 依存先

`presentation`、`config`、`usecase`。

### `presentation::ui::app::App`

#### 責務

画面の状態とセッションを管理する。

#### 入力

設定、生成結果、入力、経過時間。

#### 出力

描画に必要な状態、保存用の成績。

#### 依存先

`domain`、`usecase`。

### `presentation::ui::render`

#### 責務

TUI を描画する。

#### 入力

`App` の状態。

#### 出力

描画バッファ、Stats のボタン領域。

#### 依存先

`ratatui`。

### `presentation::audio::Audio`

#### 責務

BGM と打鍵音を再生する。

#### 入力

起動時の設定、正答と周波数。

#### 出力

音声デバイスへの再生。

#### 依存先

`rodio`。

### `usecase::generate_sentence`

#### 責務

生成元を選択し、出題文を正規化する。

#### 入力

生成元、テキスト量、プロバイダ設定。

#### 出力

出題文または I/O エラー。

#### 依存先

`domain`、サンプル、Groq API。

### `usecase::history_stats`

#### 責務

成績履歴を集計する。

#### 入力

`HistoryEntry` の列。

#### 出力

`HistoryStats`。

#### 依存先

`domain`。

### `config`

#### 責務

設定と履歴を読み書きする。

#### 入力

設定の下書き、成績、読み込み・リセット要求。

#### 出力

保存結果、読み込み結果、警告。

#### 依存先

`domain`、ファイルシステム。

## 4. モジュール構成

| パス | 主な内容 |
| --- | --- |
| `src/main.rs` | 起動、終了、端末復元 |
| `src/runtime/session.rs`、`src/runtime/input/` | イベントループ、画面別の入力、生成スレッド |
| `src/presentation/ui/app/`、`src/presentation/ui/render/` | 画面状態、設定の下書き、描画 |
| `src/domain/` | `TypingSession`、`RhythmSession`、設定と履歴の型 |
| `src/usecase/` | 生成、WPM と正確率の計算、履歴集計 |
| `src/config/` | パス解決、設定と履歴の読み書き、暗号化 |

## 5. 依存関係

- `crossterm` は入力と端末制御を担当する。`ratatui` は描画を担当する。
- `reqwest` による同期 HTTP リクエストは、Groq プロバイダに閉じる。
- `serde` と `serde_json` は保存形式と API の JSON を扱う。`ring` は API Key の暗号化を担当する。
- 最低 Rust バージョンは `Cargo.toml` の `rust-version` で示す。
  開発環境は最新版に追従する。ツールチェーンを固定するファイルは設けない。
- Cargo の lint 設定を正とする。`.vscode/settings.json` はエディタ側の TOML 検証を調整する。
  manifest の解釈は `cargo metadata --no-deps --format-version 1` で確認する。

## 6. データ設計

- `AppConfig` は Groq の `ProviderConfig` と `GameSettings` を保持する。
- 設定は `config.json` の `groq` と `game` に保存する。鍵は `config.key` に保存する。
- `history.json` は通常モードの `HistoryEntry` を保存順で保持する JSON 配列である。
- 優先設定ディレクトリは絶対パスの `XDG_CONFIG_HOME` 配下の `rtyping` とする。
  該当する値がなければ `~/.config/rtyping/` を使う。
  ホームディレクトリが取得できない場合は OS の設定ディレクトリを使う。
- 旧設定を読み込むときは、OS の設定ディレクトリにある互換パスも候補にする。
  保存と履歴の読み込みには優先設定ディレクトリを使う。
- 保存形式と互換条件は [データ仕様](SPECIFICATIONS.md#6-データ仕様) と
  [互換性](SPECIFICATIONS.md#9-互換性) を参照する。

## 7. インターフェース設計

- ランタイムは `generate(text_scale, source, provider_config)` で出題文を取得する。
- ランタイムは `save_config`、`append_history`、`reset_history` を通してファイルを更新する。
- Stats の描画は `HistoryStats` の集計値を使う。
  ランタイムは、描画結果が返すボタン領域とクリック位置から操作を判定する。
- Stats の表示を変更する場合は、履歴形式と集計定義を維持する。
- Groq の `build_prompt` は、目標文字数、variation seed、場面カテゴリを使う。
  seed と場面をリクエストごとに生成する。保存する設定には含めない。
  最終文字数は生成元に共通の正規化処理で制御する。

## 8. 処理フロー

1. `main` は設定と履歴を読み込み、端末と音声を初期化する。
2. ユーザがプレイモードを選ぶと、ランタイムが Loading に切り替え、出題文を生成する。
3. 生成結果が届くと、ランタイムは Typing または RhythmTyping を開始する。
4. 端末入力と経過時間でセッションを更新する。画面の切り替え時は表示と差分描画用のバッファを消去する。
5. セッションが完了すると Result を開く。通常モードでは Result に進む前に成績を追記する。
6. Stats は読み込み済みの履歴を集計する。リセットが成功すると、画面内の履歴を空にする。
7. 終了時に端末の入力モード、画面、マウス捕捉、カーソルを復元する。

### リリース自動化

- `version-check.yml` は `Cargo.toml` の package version を直前コミットと比較する。
  変更時だけ後続ジョブを実行する。
- Release の前に `make check` と `make build` を実行する。PR では Linux と macOS で
  `make check` を実行する。
- OS 別ジョブは `cargo build --locked --release --target` でビルドし、成果物をアップロードする。
- 単一のジョブが全成果物を収集する。前回のバージョンタグから現在のコミットまでの変更履歴を含む
  `RELEASE_NOTES.md` を生成し、`softprops/action-gh-release` に渡す。
- Release 作成後に公開済み Release の保持処理を実行する。対象の判定と失敗時の動作は `REL-011` に従う。

## 9. 状態管理

- `App` は `AppState`、選択位置、Help の表示状態、設定の下書き、履歴を保持する。
- 通常モードと Practice Mode は `TypingSession` を使う。Rhythm Mode は `RhythmSession` を使う。
- WPM 履歴はラウンドの開始時に初期化する。終了時の内容は通常モードと Practice Mode の Result で再利用する。
- Config では編集値を下書きに置く。フィールドを移動すると、移動先の末尾にカーソルを置く。
  保存に成功すると設定を適用する。Esc を押すと下書きを破棄する。
- 現在文字の強調、メニューの選択マーカー、出題文の余白は描画層で決める。
  描画層は入力判定と画面遷移の結果、および WPM 履歴を参照する。
- 画面の遷移条件は [状態の仕様](SPECIFICATIONS.md#4-状態) を参照する。

## 10. エラー処理

- 起動時に設定を読み込めない場合は、エラーを表示し、既定の設定で起動する。
  復号だけに失敗した場合は、非秘密情報を復元し、API Key を空にする。
- 破損した履歴は警告付きの空の履歴として読み込む。追記する場合は破損データを先に退避する。
- Groq リクエストには接続 5 秒、全体 20 秒のタイムアウトを設ける。
  生成が失敗すると Menu に戻り、エラーを表示する。再実行はユーザがメニューから選ぶ。
- 設定、成績の追記、履歴リセットの保存エラーは画面に表示する。
  画面内の設定と履歴は保存の成功後に更新する。
- イベントループの I/O エラーは起動側へ返す。端末の復元失敗は標準エラーに出力する経路も持つ。

## 11. 並行処理

- 出題文生成はワーカースレッドで行う。イベントループはチャネルから結果を受け取る。
  Loading を中断した場合は受信側を破棄する。
- 成績の追記とリセットは同じファイルロックを取得する。追記ではロック取得後に保存済みの履歴を読み直す。
- 設定と履歴は、同じディレクトリ内の一時ファイルへ書き込み、同期後の名前変更で置き換える。

## 12. セキュリティ設計

- API Key は ChaCha20-Poly1305 で暗号化する。暗号文と nonce を保存し、鍵は別ファイルで管理する。
- Unix で設定、鍵、履歴の書き込み用ファイルを新規作成するときは、モード `0600` を指定する。
- Config の描画は API Key を同じ文字数の `*` で置き換える。

## 13. ログ・監視

- 起動時の設定、履歴、音声の警告はステータスメッセージとして表示する。
- 生成や保存の失敗は操作に対応する画面で表示する。
- リリース自動化の検証、配布、保持処理の失敗は GitHub Actions のジョブ結果で確認する。

## 14. テスト容易性

- `cargo test` では計算、設定と鍵の復元、履歴の読み書き、画面遷移、描画を確認する。
- `src/usecase/wpm.rs` と `src/usecase/accuracy.rs` で計算の通常値と境界値を確認する。
- `src/usecase/generate_sentence/` で Local 生成、Groq のリクエスト、設定不足、プロンプト、正規化を確認する。
- `src/config/` で設定保存、旧形式、鍵欠損・破損、履歴の欠損・破損、保存と読み込みの往復を確認する。
- `src/runtime/` で Help 表示中の入力、Config 編集、Stats の戻り操作、
  モードごとの開始・終了条件、WPM の時間更新を確認する。
- `src/domain/rhythm.rs` と Rhythm Mode の入力・描画テストで、速度、判定、通過ミス、コンボ、結果指標を確認する。
- `src/presentation/ui/render/` の `TestBackend` で、各画面の文言、色、配置と操作案内を確認する。
  - Menu の項目、選択マーカー、操作案内の描画を確認する。
  - Loading の生成元と待機文言の描画を確認する。
  - 履歴が空の場合の Stats の文言と戻り操作の案内を確認する。
- 状態遷移テストでは、Help 表示中に Enter が無効で、Esc が Help だけを閉じることを確認する。
- 状態遷移テストでは、Stats で Enter または Esc を押すと Menu に戻ることを確認する。
- Typing と Result では、折り返し後の強調、本文とグラフの領域、WPM 履歴と無入力時の更新を確認する。
  Typing の入力テストでは、Backspace で総入力数が減らないことも確認する。
- Stats の描画バッファでは、`Frequent Misses` の棒の最小・中間・最大の文字数、ラベル、件数、行の整列を確認する。
- Unix の端末復元テストでは、画面、マウス捕捉、カーソルを戻すコマンドと書き込みエラーの返却を確認する。
- Rust のテストモジュールは原則としてファイル末尾に置く。
  `clippy::items_after_test_module` の警告は lint で検出する。
- Linux CI は [リリース保持処理の回帰テスト](../../.github/scripts/test-prune-releases.sh) を実行する。

## 15. 未決事項

- `Frequent Misses` の文字幅と列の整列は実端末で確認する。確認条件は
  [仕様の未決事項](SPECIFICATIONS.md#10-未決事項) を参照する。
