# 設計 (DESIGN)

## 外部 API 生成プロンプト

- Groq は `build_prompt` で生成したプロンプトを使う。
- `build_prompt` は目標文字数、variation seed、日常的な場面カテゴリを含める。
- variation seed と場面カテゴリはリクエストごとに生成し、Config には保存しない。
- API 側の出力トークン上限は追加せず、最終文字数は既存の正規化処理で制御する。

## Config 入力編集

- Config 画面では、`Up` / `Down` / `Tab` が編集対象フィールドを移動する。
- 文字列フィールドでは、`Left` / `Right` がフィールド内の入力位置を移動する。
- 文字入力は現在入力位置へ挿入し、`Backspace` は現在入力位置の直前の文字を削除する。
- フィールド移動時は、移動先フィールドの末尾へ入力カーソルを置く。
- 編集値は下書きに保存する。保存が成功した場合に実行中の設定を更新し、`Esc` の場合は下書きを破棄する。
- API key 欄は実値を保持したまま、描画時だけ実文字数と同じ長さの `*` に置き換える。
- `SoundEnabled` は Space トグル専用の非文字列フィールドとして扱い、文字列編集操作では変更しない。

## 設定保存

- 保存先は優先パスの `~/.config/rtyping/` 配下を使う。
- `config.json` の `groq` セクションに URL、モデル、暗号化済み API key を保存する。旧設定の `google` セクションは読み飛ばす。
- `config.json` の `game` セクションにタイムアウト、テキスト量、周波数、サウンド設定、リズムモード速度を保存する。古い設定ファイルでリズムモード速度がない場合は既定値 2 を使う。
- `config.key` は別ファイルで管理し、起動時は優先パスと互換パスの候補を順に試す。
- 旧 AEAD ラベルと旧 XOR 形式の API key も復元対象に含める。
- `history.json` には Timed セッションの成績履歴を保存する。
- `history.json` が存在しない場合は、履歴が空であるものとして扱う。ファイルが壊れている場合も履歴が空であるものとして扱い、警告を表示する。

## 開発環境設定

- 最低 Rust バージョンは `Cargo.toml` の `rust-version = "1.100"` で示す。開発環境は最新版へ追従し、`rust-toolchain.toml` による固定は行わない。
- `Cargo.toml` の `[lints.cargo]` で `unused_dependencies = "deny"` を設定する。
- `Cargo.toml` の `[lints.clippy]` は Cargo 標準の lint 設定として維持する。
- エディタ拡張のスキーマが Cargo の lint テーブルに追従していない場合は、`.vscode/settings.json` の TOML 検証設定で対象診断を抑制する。
- manifest 構文の確認は `cargo metadata --no-deps --format-version 1` を用いる。

## リリース自動化

- `.github/workflows/version-check.yml` は `Cargo.toml` の package version を Release の source of truth とする。
- `check-version` job は現在 version と直前コミットの version を比較し、変更時だけ後続 job を実行させる。
- PR では Linux と macOS で `make check` を実行する。
- Release 前検証 job は `make check` と `make build` を実行し、lint 抑制や warning 回避ではなく現行の品質ゲートをそのまま使う。
- OS 別 build job は `cargo build --release --target ...` と成果物 upload だけを担当し、GitHub Release は作成しない。
- 単一の release job が全 artifact を download し、`RELEASE_NOTES.md` を生成して `softprops/action-gh-release` に渡す。
- リリースノートは Git の前回 version tag から現在 commit までの commit subject を含め、成果物名を列挙する。
- Release 作成を matrix job から分離することで、同じ tag / Release に対する並列書き込みを避ける。

## テスト方針

- `src/usecase/wpm.rs`
  - 計算式の正常系と境界値を固定する。
- `src/presentation/ui/app/typing.rs`
  - WPM 履歴がセッション開始時に初期化され、入力や経過時間更新に応じて追記されることを固定する。
- `src/presentation/ui/render/result.rs`
  - 結果画面のレイアウトが指標領域と WPM グラフ領域を両立できることを確認する。
- accuracy 計算ロジック
  - 正常系と `typed_count = 0` の境界値を固定する。
- `src/presentation/ui/app/typing.rs`
  - 総入力数が `Backspace` で減らないことを固定する。
- `src/usecase/generate_sentence.rs`
  - ローカル生成、URL 組み立て、設定不足時の失敗、外部 API 用プロンプト、正規化処理を確認する。
- `src/config/mod.rs`
  - 公開入口の設定ロード・保存を確認する。
- `src/config/storage.rs`
  - 保存往復、鍵欠損、鍵破損、旧形式互換、壊れた JSON を確認する。
- `src/runtime/input/config_screen.rs`
  - Config 入力受理ルールを固定する。
- `src/runtime/input/gameplay.rs`
  - プロバイダ設定選択、生成結果反映、ゲーム進行中の状態遷移を固定する。`Practice Mode`、`timeout=0`、モードごとの入力判定、`Esc` 復帰の挙動もここで固定する。
- `src/runtime/session.rs`
  - イベントループと状態更新の接続点を固定する。タイマー更新に伴う WPM 履歴反映もここで確認する。
- リズムモード
  - 速度設定の境界値、メニュー遷移、Local 生成経路、時間経過による表示位置、入力許容幅、通過 miss、結果指標分離を確認する。
- `src/usecase/history_stats.rs`
  - 自己ベスト、平均、直近10回、頻出ミス文字の集計を固定する。
- `src/config/history_storage.rs`
  - 履歴ファイルの missing / broken / save round trip を確認する。
- `src/runtime/input/menu.rs`
  - Help 表示中は通常メニュー確定を実行せず、`Esc` で Help だけを閉じる状態遷移を確認する。
- `src/runtime/input/stats.rs`
  - `Enter` / `Esc` が Stats 画面から Menu へ戻る状態遷移を確認する。
- `src/presentation/ui/render/menu.rs`、`src/presentation/ui/render/loading.rs`、`src/presentation/ui/render/stats.rs`
  - `TestBackend` の描画バッファから主要文言を確認し、実際の TUI 出力に近い粒度で回帰を検出する。
