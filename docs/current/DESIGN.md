# 設計 (DESIGN)

## モジュール責務

- `src/main.rs`
  - 設定読み込み、端末初期化、終了処理を担当する（CLI 引数解析は行わない）。
- `src/runtime/mod.rs`
  - ランタイム構成要素を束ねる。
- `src/runtime/session.rs`
  - イベントループ、画面更新、ラウンドの開始時刻、終了時の成績保存の呼び出しを担当する。
- `src/runtime/input/mod.rs`
  - 状態別入力処理を束ねる。
- `src/runtime/input/menu.rs`
  - Menu 状態の入力処理を担当する。`Practice Mode` 選択時の開始条件切り替えと `Stats` への遷移もここで扱う。
- `src/runtime/input/config_screen.rs`
  - Config 状態の入力処理を担当する。入力欄の上下移動、左右カーソル移動、カーソル位置への文字挿入、保存、破棄を扱う。
- `src/runtime/input/gameplay/`
  - Loading、Typing、RhythmTyping、Result の入力処理と生成ジョブの反映を担当する。各ジョブは専用のチャネルを持つ。
- `src/domain/typing.rs`
  - 入力位置、通常モードと Practice Mode の入力ルール、総入力数とミスを管理する。
- `src/presentation/audio.rs`
  - BGM と正答音を同じ音声デバイスで再生する。初期化に失敗した場合は呼び出し元へ理由を返す。
- `src/domain/config.rs`
  - 設定モデルを保持し、UI と永続化の共有境界を担う。`GameSettings`（timeout / text_scale / freq / sound_enabled を文字列で管理）を含む。
- `src/domain/history.rs`
  - 成績履歴の保存単位とモード種別を保持する。
- `src/presentation/ui/app/`
  - TUI の状態、タイピングセッション、WPM 履歴、設定の下書き、入力カーソル、履歴統計を保持する。
  - WPM 履歴には、入力操作の有無を判定するための進行状態も持たせる。
- `src/presentation/ui/app/menu.rs`
  - 現在の設定からタイトル画面で表示可能なメニュー項目を組み立てる。GroqCloud の開始項目は、Groq の `API URL`、`API Key`、`Model` がすべて空でない場合だけ含める。
- `src/presentation/ui/render/mod.rs`
  - 画面描画の入口を束ねる。
- `src/presentation/ui/render/menu.rs`
  - Menu 画面を描画する。`Practice Mode` と `Stats` を含むタイトルメニューを描画し、外部プロバイダの開始項目は `App` が返す表示可能リストに従う。
  - 描画テストでは `ratatui::backend::TestBackend` を使い、選択マーカー、常設メニュー項目、操作ヒントがバッファに含まれることを確認する。
- `src/presentation/ui/render/config_screen.rs`
  - Config 画面を描画する。`Groq` セクションと `Game Settings` セクションを表示し、現在の Config 入力カーソル位置に端末カーソルを置く。
  - 2ブロックの枠線は端末の既定の前景色を使い、見出しは青で描画する。値は1行で描画し、幅が足りない場合は選択中の値を横にずらしてカーソルをブロック内に表示する。
- `src/presentation/ui/render/loading.rs`
  - Loading 画面を描画する。
  - 描画テストでは生成元名と待機文言がバッファに含まれることを確認する。
- `src/presentation/ui/render/typing.rs`
  - Typing 画面を描画する。出題文字列領域と WPM 線グラフ領域を分離して配置する。
  - `Target Text` ブロックは端末の既定の前景色で枠線を描画する。出題本文の前に2行、出題本文の後に2行の空行を置く。
  - 出題本文が折り返される場合は、折り返し後の本文行全体を本文として扱い、その後に2行の空行を置く。
  - `Target Text` ブロックは枠線込みで最低8行を確保する。WPM グラフと両立できない高さでは、グラフを非表示にして本文領域を優先する。
  - 出題文字列上には端末カーソルを表示せず、現在入力すべき文字を `Yellow + Bold` で強調する。
  - 未来の未入力文字は `Gray`、正答済み文字は `Green`、誤入力位置は `White` on `Red` background で描画する。
  - 現在文字の強調は、折り返し後の位置と一致するように出題本文の文字 index で決める。現在文字が表示範囲を越えると本文をスクロールする。
  - 補助関数を先に、`#[cfg(test)] mod tests` をファイル末尾に置くことで、Clippy の構造警告を避ける。
- `src/presentation/ui/render/result.rs`
  - 通常モードと Practice Mode の Result 画面に、今回の成績と最終 WPM 線グラフを表示する。
  - 全モードの Result 画面で、枠線なしの戻る案内の描画を共有する。
- `src/presentation/ui/render/stats.rs`
  - 描画の入口は `Stats` 状態でタイトル画面を先に描画する。`render_stats` はダイアログの領域を消去してから、外枠と成績を描画する。
  - 上段では Best WPM、Avg WPM、Avg Accuracy、Runs を KPI として並べる。
  - 中段では `recent_wpm` の各値と `■` の横棒を同じ行に表示する。
  - 高さが足りない場合は統計サマリ、頻出ミス、戻る操作の領域を優先し、直近 WPM は表示できる件数に絞る。
  - 下段では頻出ミス文字を横棒グラフで表示する。
  - 履歴が空の場合も各見出しを同じ位置に描画し、直近の WPM の領域に履歴がないことを伝えるメッセージを表示する。
  - リセットボタンと確認ダイアログのボタンを描画する。描画したボタンの領域をマウス入力の判定に渡す。
  - 描画テストでは、履歴がある場合と空の場合で見出しの位置と色を比較する。確認ダイアログの枠線、メッセージ、空行、ボタンの反転表示を確認する。
- `src/presentation/ui/render/wpm_graph.rs`
  - Typing / Result 両画面で共通利用する WPM グラフ描画補助を担当する。
  - `Canvas` と折れ線描画を使い、高い線分をオレンジで強調する。
  - グラフの `Block` は呼び出し元で指定する。Typing は枠線なしで表示し、Result は薄い黄色の枠線を指定する。
- `src/usecase/wpm.rs`
  - WPM 計算ロジックを提供する。
- `src/usecase/history_stats.rs`
  - 保存済み履歴から自己ベスト、平均、直近推移、頻出ミス文字を集計する。
- `src/config/mod.rs`
  - 設定永続化と履歴永続化の入口を提供する。
- `src/config/paths.rs`
  - 設定ファイルと鍵ファイルの探索を担当する。
- `src/config/crypto.rs`
  - API key の暗号化・復号を担当する。
- `src/config/storage.rs`
  - 設定の保存形式変換、互換復元、ファイル入出力を担当する。
- `src/config/history_storage.rs`
  - `history.json` の読み込み、追記、リセットを担当する。追記するときはロックを取得してから、最新の履歴を読み直す。履歴ファイルが壊れている場合は原本を退避する。
  - リセット時は追記と同じロックを取得し、対象ファイルを空の JSON 配列で原子的に置き換える。
- `src/config/file_write.rs`
  - 設定と履歴のファイルロック、および一時ファイルからの原子的な置き換えを担当する。設定の鍵作成は設定ファイルのロック内で行う。
- `src/usecase/generate_sentence.rs`
  - ローカル生成と外部 API 生成の統一入口を提供する。

## 実行フロー

1. `main` が設定を読み込む。
2. `main` が端末を初期化する。`sound_enabled` が `true` の場合のみ BGM を開始する。音声の初期化に失敗しても警告を表示して起動する。
3. `runtime` がイベントループを実行し、`AppState` ごとの入力処理を分岐する。
4. タイトルメニューは現在の設定に応じて表示可能な項目だけを描画し、上下キー移動も同じ項目リストを巡回する。
5. タイトルメニューの開始系項目を選択した場合は、選択項目に対応する生成元と制限時間モードを `App` に反映したうえで別スレッドの文字列生成を開始し、結果をチャネルで受け取る。`Practice Mode` は `Local` 生成と `timeout=0` を組み合わせる。
6. `Rhythm Mode` は `Local` 生成を指定して同じ生成ジョブ経路を使い、生成結果受領後に `RhythmTyping` へ遷移する。
7. 外部 API 生成の場合、`usecase::generate_sentence` がプロンプト内にリクエストごとの variation seed と日常的な場面カテゴリを含める。
8. 生成結果は正規化層で ASCII ベースへ整形し、`TextScale` から算出した目標文字数以下に切り詰める。
9. `Typing` 中はイベントループがラウンドの開始時刻から経過秒数を計算し、WPM 履歴を更新する。全文入力または期限到達で `Result` へ遷移する。入力の処理時にすでに期限へ達している場合は、期限到達を優先する。
10. `Typing` 中の WPM 履歴は、入力操作がない区間でも 2 秒の猶予までは直前の WPM 推移を維持し、猶予経過後に 0 として記録する。
11. `timeout=0` の場合はタイムアウト遷移を行わず、全文入力完了まで `Typing` を維持する。
12. 通常モードでは誤入力でも入力位置を進める。Practice Mode は正しい入力の場合にだけ位置を進める。`Backspace` は入力済み文字列を1文字戻し、総入力数とミス数は維持する。誤入力時は正解側の文字を記録する。
13. `Typing` 中に `Esc` を押した場合は `Menu` に戻り、進行中のセッションを破棄する。
14. `RhythmTyping` 中は経過時間と `RhythmSpeed` から各文字の現在列を計算し、画面左端から3文字目の `^` 位置を基準に描画と入力判定を行う。
15. `RhythmTyping` 中は空白を入力対象にせず、文字間隔としてのみ保持する。入力判定は内側許容幅を `Hit`、外側許容幅を `OK`、不一致または通過を `Miss` として集計し、直近判定、Miss 数、Hit+OK 数をリアルタイム表示する。
16. `RhythmTyping` 中は `Hit` と `OK` の連続数をコンボとして `RhythmSession` に保持し、`Miss` で 0 に戻す。表示層は 2 以上のコンボだけを `^` 付近に描画する。
17. `RhythmTyping` 完了時は履歴保存を行わず、リズムモード専用指標を `Result` へ表示する。
18. 通常モードの完了時は、`timeout=0` の場合も Result 遷移前に `history.json` へ追記する。失敗時は Result に理由を表示する。Practice Mode の成績は保存しない。
19. `Result` 描画時は総入力数と `incorrects` から正確率を算出し、未入力終了時は `0.0%` を表示する。
20. `Result` 描画時は `App` が保持している `wpm_history` をそのまま使い、タイピング終了時点のグラフを固定表示する。リズムモードでは WPM グラフを表示しない。
21. `Stats` 選択時はタイトル画面に成績ダイアログを重ねる。`Enter` または `Esc` でダイアログを閉じ、`Stats` の選択を維持する。
    リセットボタンを左クリックすると、確認ダイアログを表示する。`Yes` を左クリックすると、保存した履歴をリセットする。リセットに成功した場合は、画面に表示した履歴も消去する。`No` を左クリックするか `Esc` を押すと、Stats 画面に戻る。
22. 終了時は端末を復元し、音声デバイスと BGM を解放する。

- raw mode の有効化直後に `std::mem::DropGuard` を作成し、端末初期化の途中終了や panic の巻き戻し時にも端末の復元を試みる。
- 通常終了時は復元結果を返し、成功後に guard を解除する。途中終了時の復元失敗は標準エラーへ出力する。raw mode の解除が失敗しても画面、マウス捕捉、カーソルの復元を試みる。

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

## 保守メモ

- UI 仕様変更を伴わない内部整理では、まず `runtime/session` と `runtime/input` の責務境界を確認する。
- 新しい生成元や設定項目を追加する場合は、`domain::config::AppConfig`、`ConfigField`、`provider_config_for_source`、描画処理の順に追うと全体を把握しやすい。
- タイトルメニュー項目を変更する場合は、`MenuItem`、`App` の選択遷移、`runtime/input/menu` の確定処理、`render/menu` の表示を同時に更新する。
- タイトルメニューの選択マーカーだけを変更する場合は、`src/presentation/ui/render/menu.rs` の `menu_line` に閉じ、`MenuItem` と `runtime/input/menu` は変更しない。
- `Practice Mode` を追加する場合は、メニュー項目の並び順と `timeout=0` の一時上書きが結果画面復帰後に通常値へ漏れないように確認する。
- 詳細なミス統計を追加する場合は `App` のカウンタ追加だけでなく、`Backspace` を含む入力イベント定義と結果画面文言を同時に見直す。
- Stats 画面の見せ方を改善する場合は、保存済み履歴の再集計ではなく `HistoryStats` の既存フィールドを描画用に整形する。
- タイムアップなしの練習モードを追加する場合は、`timeout=0` の扱いとタイマー停止条件を先に固定する。
- Typing / Result 画面のレイアウト変更時は、主要テキストの可読性、Sparkline 領域との非重複、狭い端末での退避挙動を同時に確認する。
- Typing 画面のグラフ色分けを追加する場合は、通常色と強調色の境界を履歴の高値に合わせ、無入力区間は 0 に落とす。
- Typing 画面の現在位置表示を変更する場合は、出題文字列の可読性を損なわないよう、端末カーソルではなく文字スタイルで位置を示す。
- Typing 画面の現在文字強調を調整する場合は、文字数からの単純換算ではなく、折返し後に描画される各文字の index に合わせる。改行ごとのずれはこの層で吸収する。
- Typing 画面の `Target Text` ブロック余白を変更する場合は、本文前後の空行と現在文字強調の index 対応を維持する。
- `GameSettings` のフィールドは `String` 型で保持する。これにより UI の入力処理が統一され、数値バリデーションは保存時または使用時に行う。
- リズムモードの速度も `GameSettings` の文字列フィールドとして保持し、使用時に 1 から 5 の範囲へ正規化する。
- Rust モジュールでテストを追加する場合は、通常項目の後に `#[cfg(test)] mod tests` を置く配置を維持する。

## Agent Hook Pipeline

- `verify_pipeline.sh` は Git の `HEAD` に対する Rust 関連 pathspec の差分と未追跡ファイルから fingerprint を作る。
- state は phase、check fingerprint、validated fingerprint を保存する。対象変更がなければ phase にかかわらず検証を実行しない。
- 対象 fingerprint が validated fingerprint と異なる時は `check_pending` から開始する。check 成功時にその fingerprint を保存し、次の Stop で一致している場合だけ build を実行する。
- build 実行後にも fingerprint を再確認し、一致した時だけ validated fingerprint として保存する。
- PreToolUse の JSON は dispatcher で読み捨てず、guard script が直接標準入力から読む。

## Frequent Misses の文字変更（承認済み・実表示未確認）

- 変更責務は描画層に限定する。`src/presentation/ui/render/stats.rs` の `format_mistake_bar` が返す横棒文字を `█` から `■` へ置換する。
- 同ファイルの既存描画バッファテストで四角の個数と行の整列を確認する。計算、`HistoryStats`、履歴保存、画面遷移には変更を加えない。
- Stats の `Recent 10 WPM` と `Frequent Misses` は `■` の文字定義を共有する。Typing / Result の線グラフと装飾は別の描画処理を使う。
- OS 別の文字分岐、フォント検出、追加設定、依存関係は導入せず、全 OS で同じ U+25A0 を出力する。
- 前提：受け入れ対象の端末・フォントでは `■` の字形に隙間があり、描画側と端末側の幅解釈が一致する。この前提は実端末で検証し、成立しなければ仕様案を見直す。
- 検証と Open Questions は [文字変更の仕様](SPECIFICATIONS.md#frequent-misses-の文字変更承認済み実表示未確認) に集約する。
