# 仕様 (Specifications)

## 1. 概要

アプリの画面、入力、出題文生成、設定、成績履歴、リリースの動作を定める。
`SPEC` は動作のまとまりを示す。既存の `RUN`、`CFG`、`GEN`、`HIS`、`REL` は個々の仕様を示す。

## 2. 対象要件

[要件定義](REQUIREMENTS.md#4-機能要件) の REQ-F-001 から REQ-F-008 を対象とする。

## 3. システム動作

### Runtime

#### SPEC-001 タイトル画面の操作

対応要件は `REQ-F-001`。

アプリの起動後、ユーザは表示中の項目を選ぶ。生成の開始後、アプリは Loading を表示する。

- `RUN-001`
  - タイトルメニューは `Play with Local Generation`、`Play with GroqCloud Generation`、
    `Rhythm Mode`、`Practice Mode`、`Stats`、`Config` の順に中央寄せで表示する。
  - 上下キーは表示中の項目を表示順に巡回する。
  - 通常のタイトルメニューでは `q` または `Esc` で終了する。Help 表示中は `Esc` で Help を閉じる。ステータスメッセージ表示中は
    `q` または `Esc` でメッセージを閉じる。
- `RUN-002`
  - `Play with Local Generation` 選択時は `Local` 生成で `Loading` に遷移し、生成完了で `Typing`
    に進む。
- `RUN-003`
  - `Practice Mode` 選択時は `Local` 生成かつタイムアウト無効で `Loading` に遷移し、生成完了で `Typing` に進む。
- `RUN-005`
  - `Play with GroqCloud Generation` は Groq の `API URL`、`API Key`、`Model`
    がすべて空でない場合だけ表示し、選択時は `Groq` 生成で `Loading` に遷移し、生成完了で `Typing` に進む。
- `RUN-006`
  - `Stats` 選択時は保存済み履歴を表示するダイアログを開く。
- `RUN-008`
  - `Loading` 中に `Esc` を押すと待機を終了し、`Menu` に戻る。中断した生成結果は次の画面に反映しない。
- `RUN-040`
  - `Menu` 画面の選択中項目は、項目ラベルの左に `▶︎` と空白を付けて表示する。
- `RUN-041`
  - `Menu` 画面の非選択項目は、項目ラベルの左に空白を 2 文字付ける。ラベルの開始位置は選択項目とそろえる。
- `RUN-050`
  - `Menu` 画面は `Rhythm Mode` を `Practice Mode` の前に表示する。
- `RUN-051`
  - `Rhythm Mode` は `Local` 生成を使用し、GroqCloud の設定状態に依存しない。

### Sentence Generation

#### SPEC-002 出題文の生成

対応要件は `REQ-F-002`。

生成元とテキスト量を受け取る。Groq の場合はプロバイダ設定も受け取る。

- `GEN-001`
  - `Local` 生成はサンプルテキストから空でない文字列を返す。
- `GEN-003`
  - Groq は設定不足時に `io::Error` を返す。
- `GEN-004`
  - 目標文字数は `max(TextScale, 4) * 5` とする。
  - 生成結果を ASCII に正規化し、目標文字数で切り詰める。
  - 正規化後に出題文が空の場合は `typing practice fallback text` を目標文字数まで使う。
- `GEN-005`
  - Groq のプロンプトは、リクエストごとに異なる variation seed と日常的な場面カテゴリを含める。
- `GEN-006`
  - Groq のリクエスト本文では出力トークン上限の指定を省略する。

### Config

#### SPEC-003 設定の編集と保存

対応要件は `REQ-F-003`。

ユーザが Config を開くと、アプリは設定の下書きを作る。Enter で保存する。

- `CFG-008`
  - Config 画面では `Timeout`（秒）、`TextScale`（文字数スケール）、`Freq`（Hz）、`SoundEnabled`
    （true/false）を編集できる。
- `CFG-009`
  - `SoundEnabled` フィールドではスペースキーでトグル操作を行う。
- `CFG-011`
  - BGM は起動時の設定を使用し、再起動後に反映される。キープレス音は設定変更後即時反映される。
- `CFG-012`
  - `Config` 画面では、現在フォーカスしている入力欄の現在入力位置にカーソルを表示する。
- `CFG-013`
  - `Config` 画面の文字列入力欄では、`Left` / `Right` で入力位置を 1 文字ずつ移動する。
- `CFG-014`
  - `Config` 画面の文字入力は現在入力位置へ挿入し、挿入後のカーソルは挿入文字の後ろへ移動する。
- `CFG-015`
  - `Config` 画面の `Backspace` は現在入力位置の直前の文字を削除し、削除後のカーソルは 1 文字左へ移動する。
- `CFG-016`
  - `Config` 画面の API Key 欄は平文を表示せず、実文字数と同じ長さの `*` で表示する。
- `CFG-017`
  - `SoundEnabled` は文字列入力欄ではないため、`Left` / `Right`、文字入力、`Backspace` で値を変更しない。
- `CFG-019`
  - Config 画面では `Groq` と `Game Settings` の2ブロックを端末の既定の前景色の枠線で囲む。見出しは青で表示する。
  - Config を開いたときは Groq の `API URL` にフォーカスを置く。
  - 各ブロックの上枠に見出しを表示する。設定項目の間に1行空け、最後の設定項目の直後に下枠を表示する。
- `RUN-009`
  - `Config` 画面の変更は保存に成功したときに適用する。`Esc` は編集を破棄し、`Backspace` はカーソル直前の文字を削除する。
- `RUN-052`
  - `Config` 画面の Game Settings は `RhythmSpeed` を表示し、値は文字列として編集できる。

### 通常モードと Practice Mode

#### SPEC-004 入力と終了条件

対応要件は `REQ-F-004`。

出題文の生成が成功すると Typing を開始する。入力と経過時間に応じて画面を更新する。

- `RUN-010`
  - `Typing` 中に全文入力またはタイムアウトで `Result` に遷移する。
- `RUN-011`
  - Config で `timeout=0` に設定した通常モードは、全文入力時に `Result` に遷移し、成績を保存する。時間制限は適用しない。
- `RUN-012`
  - `Practice Mode` で開始した `Typing` は、全文入力時のみ `Result` に遷移する。
- `RUN-013`
  - 通常モードでは誤入力でも入力位置を1文字進める。`Practice Mode` では入力文字がターゲット文字と一致した場合にだけ入力位置を進める。
    どちらのモードでも誤入力はミス数に含める。
- `RUN-014`
  - `Typing` 中に `Esc` を押すと `Menu` に戻る。
- `RUN-027`
  - `Typing` 画面では、出題文字列上へ端末カーソルを表示しない。
- `RUN-029`
  - `Typing` 画面の現在入力すべき文字は `Yellow + Bold` で表示し、下線は付けない。
- `RUN-030`
  - `Typing` 画面の未来の未入力文字は `Gray` で表示する。
- `RUN-031`
  - `Typing` 画面の正答済み文字は `Green`、誤入力位置は `White` on `Red` background で表示する。
- `RUN-032`
  - `Typing` 画面では、出題文字列が改行で折り返されても現在入力すべき文字の強調が表示上の現在位置と一致する。
- `RUN-043`
  - `Typing` 画面の `Target Text` ブロックは、出題本文の前に2行の空行を描画する。
  - `Target Text` の枠線は端末の既定の前景色で描画する。
- `RUN-044`
  - `Typing` 画面の `Target Text` ブロックは、出題本文の後に2行の空行を描画する。
- `RUN-045`
  - 出題本文が折り返しで複数行になる場合、`Target Text` ブロックは折り返し後の本文全体の後に2行の空行を描画する。
- `RUN-047`
  - `Typing` 画面で WPM グラフを表示する場合、`Target Text` ブロックには枠線込みで最低8行を割り当て、内側に本文前2行、
    本文2行、本文後2行を表示できる高さを確保する。
- `RUN-048`
  - `Typing` 画面の高さが不足し、WPM グラフと `Target Text` の最低高さを両立できない場合は、WPM グラフより
    `Target Text` の可読性と上下余白を優先する。

### 結果と WPM の推移

#### SPEC-005 結果と WPM の表示

対応要件は `REQ-F-005`。

アプリは Typing 中に WPM の推移を記録し、終了時の記録と成績を Result に表示する。

- `RUN-015`
  - 通常モードと Practice Mode の `Result` ブロックは、空行1行、`Typed`、`Misses`、`Accuracy`、
    `Time`、`WPM`、`Source`、空行1行の順に表示する。
  - 全モードの `Result` 画面では、メニューへ戻る案内を枠線なしで表示する。`Enter` でタイトル画面に戻る。
- `RUN-016`
  - `Typed` は `Backspace` で減らない総入力数 `total_typed_count` を表示する。
- `RUN-017`
  - `Accuracy` は
    `accuracy = (total_typed_count - incorrects) / total_typed_count * 100` で算出し、
    小数 1 桁で表示する。
- `RUN-018`
  - `total_typed_count = 0` のまま `Result` に遷移した場合、`Accuracy` は `0.0%` と表示する。
- `RUN-019`
  - `Misses` は既存の `incorrects` をそのまま表示し。
- `RUN-020`
  - `Typing` 画面は現在 WPM の数値表示に加えて、`ratatui` の線グラフ系ウィジェットによる WPM 推移グラフを表示する。
- `RUN-021`
  - `Result` 画面は `Typed`、`Misses`、`Accuracy`、`Time`、`WPM` に加えて、セッション終了時点の WPM
    推移グラフを表示する。
- `RUN-022`
  - WPM 推移グラフは各画面の本文領域と別座標に配置し、本文テキストと重ならない。
- `RUN-023`
  - WPM 推移サンプルはタイピング開始時に空で初期化し、タイピング中の再描画に合わせて更新する。
- `RUN-024`
  - `Result` 画面の WPM グラフは、Typing 中に蓄積した `wpm_history` の最終内容をそのまま表示し、
    結果画面専用の別履歴は持たない。
- `RUN-025`
  - 画面サイズが不足する場合でも、各画面の主要情報の可読性を優先し、グラフは縮小または簡略表示しても重なりを起こさない。
- `RUN-033`
  - `Typing` 画面の WPM グラフは、セッション内で高い WPM に相当する線分をオレンジで強調し、それ以外は既定の緑系配色を使う。
- `RUN-034`
  - `Typing` 中の WPM 履歴は、入力操作が発生していない区間でも最後の入力から 2 秒の猶予までは直前の WPM 推移を維持し、猶予経過後に 0
    として記録する。
- `RUN-037`
  - Result 画面には今回の成績を表示する。保存済み履歴の統計は Stats 画面で表示する。
- `RUN-049`
  - Typing の `WPM Trend` は枠線なしで描画する。Result の `Final WPM Trend` は薄い黄色の枠線で描画する。
  - WPM グラフは緑系の線色で描画し、高値部分をオレンジで強調する。

### 成績履歴と Stats

#### SPEC-006 成績の保存、表示、リセット

対応要件は `REQ-F-006`。

通常モードを完了すると成績を保存する。ユーザが Stats を開くと保存済みの成績を集計して表示する。

- `RUN-035`
  - Timed セッション完了時は WPM、Accuracy、Miss count、入力時間、生成元、モード、正解側ミス文字を `history.json`
    へ追記する。
  - 別の起動が保存した結果も保持する。壊れた履歴は追記前に同じディレクトリへ `history.json.corrupt-*` として退避する。
    保存に失敗した場合は Result に理由を表示する。
- `RUN-036`
  - Practice Mode 完了時は `history.json` へ追記しない。
- `RUN-038`
  - Stats 画面は保存済み履歴から自己ベスト WPM、平均 WPM、平均正確率、直近10回の WPM 推移、
    頻出ミス文字を成績ダッシュボードとして表示する。
- `RUN-039`
  - Stats ダイアログで `Enter` または `Esc` を押すと閉じる。タイトル画面では `Stats` の選択を維持する。
- `RUN-073`
  - Stats 画面は Best WPM、Avg WPM、Avg Accuracy、Runs を上段の KPI として表示する。
- `RUN-074`
  - Stats ダイアログはタイトル画面の中央に外枠付きで重ねる。外枠の上部に `Stats` を表示する。
  - `Recent 10 WPM` は直近最大10件を保存順の古いものから1行ずつ表示する。各数値の右に横棒を表示し、棒の開始列をそろえる。
- `RUN-075`
  - Stats 画面は頻出ミス文字を多い順に横棒グラフで表示する。
- `RUN-076`
  - 履歴が空の場合、Stats 画面に `No timed history yet` と表示する。Timed セッションを完了するよう案内も表示する。
  - 同じ端末サイズでは、履歴の有無で `Performance`、`Best WPM`、`Avg WPM`、`Avg Accuracy`、`Runs`、
    `Recent 10 WPM`、`Frequent Misses` の位置と前景色を変えない。
- `RUN-078`
  - Stats ダイアログの右下に「 リセットする 」を表示する。前後に空白を1文字ずつ置き、前景色と背景色を反転する。
  - ボタンを左クリックした場合は確認ダイアログを重ねる。確認ダイアログは枠線だけを赤色にする。
  - 「本当に削除していいですか？」を表示する。メッセージの下に空行を1行置き、前景色と背景色を反転した `Yes` と `No` を表示する。
  - `No` を左クリックするか `Esc` を押すと、履歴を保持して Stats 画面に戻る。
  - `Yes` を左クリックすると、保存した履歴をリセットする。リセットに成功した場合は、履歴が空の場合の Stats 画面を表示する。
    リセットに失敗した場合は、画面に表示した履歴を保持し、失敗した理由を表示する。
- `HIS-004`
  - よく間違える文字は正解側文字を集計する。
- `HIS-005`
  - 直近10回の推移は保存順の最新10件を古い順に表示する。
- `HIS-006`
  - 直近 WPM の横棒は、WPM を10で割り、四捨五入した個数の `■` (U+25A0) で表示する。表示幅を超える部分は切り詰める。
- `HIS-007`
  - Stats 画面のミス文字横棒グラフは `frequent_mistakes` 内の最大件数を基準に長さを決める。
  - 各件数を最大 24 文字に比例換算して切り上げ、最低 1 文字を表示する。
  - 横棒には `■` (U+25A0) を連続して使う。空白や異体字セレクタは挟まない。
- `HIS-009`
  - リセット時は `history.json` の内容を空の JSON 配列に置き換える。追記と同じファイルロックを使用する。
    設定ファイルと履歴の破損時に作成した退避ファイルを保持する。

### Rhythm Mode

#### SPEC-007 リズム入力と判定

対応要件は `REQ-F-007`。

Local の出題文と設定した速度でレーンを更新する。入力と文字の通過を判定し、終了時に成績を表示する。

- `RUN-053`
  - `RhythmSpeed` の保存時検証と読み込み時の補正は `CFG-018` に従う。
- `RUN-054`
  - リズムモードの入力位置は画面左端から3文字目の `^` で示す。
- `RUN-055`
  - リズムモードでは、出題文字が秒間 `RhythmSpeed` 文字ぶん右から左へ移動する。
- `RUN-056`
  - リズムモードの空白は表示間隔を作るために使用し、入力対象文字としては扱わない。
- `RUN-056a`
  - リズムモードの非空白文字は、文字位置と文字値に応じた間隔でレーン上に配置する。
- `RUN-057`
  - リズムモードでは、`^` 位置から左へ抜けた文字を表示しない。
- `RUN-058`
  - リズムモードの入力判定は `^` 位置の前後に許容幅を持ち、内側の許容幅で一致した場合は `Hit`、外側の許容幅で一致した場合は `OK` として扱う。
- `RUN-059`
  - リズムモードで許容幅内に一致する未入力文字がない文字入力は typed と miss を増やし、直近判定を `Miss` とする。
- `RUN-060`
  - リズムモードで許容幅を超えて未入力のまま通過した文字は miss として扱い、直近判定を `Miss` とする。
- `RUN-061`
  - リズムモード中は直近判定の `Hit` / `OK` / `Miss`、Miss 数、Hit+OK 数をリアルタイム表示する。
- `RUN-062`
  - リズムモード中は直近判定の `Hit` / `OK` / `Miss` を `^` 付近にも表示し、ユーザーの入力タイミングで更新する。
- `RUN-063`
  - リズムモード中は `Hit` と `OK` を連続成功として扱い、現在の連続成功数をコンボとして保持する。
- `RUN-064`
  - リズムモード中のコンボ表示は 2 以上から開始し、1 以下では表示しない。
- `RUN-065`
  - リズムモード中のコンボ表示は上部ヘッダーではなく、`^` 付近に `{count} Combo!!` の形式で表示する。
- `RUN-066`
  - リズムモード中は入力 Miss と通過 Miss のどちらでも現在のコンボ数を 0 に戻す。
- `RUN-067`
  - リズムモード完了時の Result 画面は typed、correct、hit、ok、miss、accuracy を表示する。

### Release Automation

#### SPEC-008 配布と保持

対応要件は `REQ-F-008`。

アプリのバージョンが変わると検証とビルドを実行する。作成した Release と公開済み Release の一覧を使い、保持対象を決める。

- `REL-001`
  - `version-check.yml` は `main` への push で `Cargo.toml` が変更された場合に起動する。
- `REL-002`
  - 現在 version は `cargo metadata --no-deps --format-version 1` から取得する。
- `REL-003`
  - 直前コミットの version と現在 version が同じ場合、検証、ビルド、Release 作成は実行しない。
- `REL-004`
  - version 変更時は Release 前に `make check` と `make build` を実行する。
- `REL-005`
  - OS 別 release build job は成果物を作成し、GitHub Actions artifact として upload する。
- `REL-006`
  - 全成果物を収集した後、単一のジョブで GitHub Release を作成する。
- `REL-007`
  - Release tag は `v<version>` とする。
- `REL-008`
  - 配布成果物名は version と target triple を含む。
- `REL-009`
  - リリースノートは Markdown ファイルとして生成し、version、変更履歴、成果物一覧を含める。
- `REL-010`
  - `softprops/action-gh-release` は生成済みリリースノートを `body_path` として受け取り、
    収集済み成果物を添付する。
- `REL-011`
  - `version-check.yml` は Release 作成後、公開済み Release を公開日時の降順で並べる。
  - 公開日時が同じ場合は、Release ID が大きい方を先に並べる。
  - ワークフローは公開済みのプレリリースを保持件数に含める。ドラフトは保持件数と削除対象から除外する。
  - ワークフローは先頭の 10 件を保持し、11 件目以降の Release と添付ファイルを削除する。
  - ワークフローは削除対象の Release に対応する Git タグを保持する。
  - 一覧取得に失敗した場合、ワークフローは削除を開始せず、ジョブを失敗として報告する。
  - 削除に失敗した場合、ワークフローはジョブを失敗として報告する。

## 4. 状態

| 状態 | 進入条件 | 主な遷移先 |
| --- | --- | --- |
| Menu | 起動時、または各画面から戻った場合 | Loading、Config、Stats、終了 |
| Loading | Menu でプレイモードを選んだ場合 | Typing、RhythmTyping、Menu |
| Typing | 通常モードまたは Practice Mode の出題文が届いた場合 | Result、Menu |
| RhythmTyping | Rhythm Mode の出題文が届いた場合 | Result、Menu |
| Result | セッションが完了した場合 | Menu |
| Config | Menu で Config を選んだ場合 | Menu。保存に失敗した場合は Config にとどまる |
| Stats | Menu で Stats を選ぶか、リセット確認を閉じた場合 | Menu、StatsResetConfirmation |
| StatsResetConfirmation | Stats でリセットボタンを押した場合 | Stats |

Help を表示している間は、通常メニューの確定操作を受け付けない。
Loading を抜けた後に届いた生成結果から、ゲーム画面への遷移は起きない。

## 5. インターフェース

### API

- Config の `API URL` に JSON を POST する。認証には `API Key` を Bearer トークンとして送る。
- リクエストには `model` と `messages` を含める。`messages` には `user` ロールのプロンプトを 1 件入れる。
- 成功応答の `choices[0].message.content` を出題文として読み取る。空白などの正規化は `GEN-004` に従う。
- HTTP エラー、応答読み取り失敗、JSON 解析失敗、出題文を取得できない場合は生成失敗とする。

### CLI

- `rtyping` を起動すると TUI を開く。アプリが解釈するコマンドライン引数やオプションはない。
- 正常終了時は終了コード 0 を返す。アプリの入口から I/O エラーを返した場合は異常終了する。

### UI

- 主要なキー操作は [ヘルプ](../HELP.md#keyboard-shortcuts) を参照する。
- 各画面の表示、キー操作の補足、Stats のマウス操作は本書のシステム動作に従う。

## 6. データ仕様

### 設定

- `CFG-001`
  - 保存時に `config.json` の `groq` セクションへ URL、モデル、暗号化済み API Key を書き込む。
- `CFG-002`
  - API Key の平文は `config.json` に残さない。
- `CFG-003`
  - 次回起動時に URL、モデル、API Key を復元できる。
- `CFG-010`
  - ゲーム設定は `config.json` の `game` セクションへ文字列として保存する。
  - 旧設定に `game` またはその項目がない場合は、該当項目に既定値を使う。

### History

- `HIS-001`
  - 優先設定ディレクトリ配下の `history.json` を使用する。

`history.json` は `HistoryEntry` の JSON 配列である。各要素のフィールドは次のとおり。

| フィールド | JSON 上の値 |
| --- | --- |
| `wpm`、`accuracy` | 数値 |
| `miss_count`、`elapsed_seconds` | 整数 |
| `generation_source` | 文字列 |
| `mode` | `"timed"` |
| `missed_chars` | 正解側のミス文字の配列 |

## 7. エラー仕様

- `RUN-007`
  - 生成失敗時は `Menu` に戻り、失敗理由を表示する。
- `CFG-004`
  - 鍵が見つからない場合は URL とモデルを復元する。API Key は空欄にし、警告を表示する。
- `CFG-005`
  - `config.key` 破損時もアプリは継続し、非秘密情報だけを復元する。
- `CFG-007`
  - `config.json` の解析に失敗した場合は、エラーを表示して既定の設定で起動する。
- `HIS-003`
  - 履歴ファイルが壊れている場合は、警告を返す。アプリは履歴が空であるものとして実行を続ける。

## 8. 境界条件

- `CFG-018`
  - `Timeout` は 0 から 2,147,483,647 までの整数、`TextScale` は 0 から 1,000 までの整数、
    `RhythmSpeed` は 1 から 5 までの整数、`Freq` は正の有限数とする。不正な値は保存時に項目名を表示して拒否する。
  - 起動時の不正値は警告し、該当項目だけを既定値に戻す。`u8` として読める範囲外の `RhythmSpeed` は 1 から 5 に丸める。
  - `u8` として読めない `RhythmSpeed` は既定値 2 に戻す。
- `HIS-002`
  - 履歴ファイルが存在しない場合は、履歴が空であるものとして扱う。
- 無入力時の正確率は `RUN-018` に従う。
- 端末に十分な高さがない場合は `RUN-025` と `RUN-048` に従う。
- 公開済み Release が 10 件以下の場合、削除対象は 0 件になる。複数ページの場合も全ページを選定対象にする。
- `Frequent Misses` の最大件数が 24 の場合、件数 1、12、24 の棒はそれぞれ 1、12、24 文字になる。

## 9. 互換性

- `CFG-006`
  - 旧 AEAD ラベルと旧 XOR 形式の保存データを互換復元する。
- `CFG-020`
  - 旧 `config.json` の `google` を無視し、`groq` と `game` を読み込む。
  - 起動時の設定読み込みはファイルを書き換えない。次回の Config 保存時は `google` を出力しない。
- `HIS-008`
  - Google AI Studio でプレイした過去の履歴も Stats に集計する。

古い設定に `RhythmSpeed` がない場合は既定値 2 を使用する。
`■` は Unicode の East Asian Width が `A` (Ambiguous) の文字である。端末とフォントによって表示幅が異なる。
[文字幅データ](https://www.unicode.org/Public/17.0.0/ucd/EastAsianWidth.txt)・
[UAX #11](https://www.unicode.org/reports/tr11/)

## 10. 未決事項

- `Frequent Misses` の `■` は変更承認済み。実端末での受け入れ確認は未実施。
- macOS、Linux、Windows で、端末名とバージョン、フォント、画面サイズを記録する。
- 通常幅と狭い幅で、四角の隙間、欠落、列ずれ、表示切れを確認する。
- 四角が接するか列がずれる場合は、実端末の結果に基づいて文字の選択を見直す。
- GitHub 上の Release の保持件数は、変更の反映後に最初の Release が作成された時点で確認する。

操作の回帰確認と Release 保持処理の検証方法は [テスト方針](DESIGN.md#14-テスト容易性) を参照する。
