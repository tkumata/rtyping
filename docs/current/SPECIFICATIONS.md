# 仕様 (SPECIFICATIONS)

## Config

- `CFG-001`
  - 保存時に `config.json` の `groq` セクションへ URL、モデル、暗号化済み API key を書き込む。
- `CFG-002`
  - API key の平文は `config.json` に残さない。
- `CFG-003`
  - 次回起動時に URL、モデル、API key を復元できる。
- `CFG-004`
  - `config.key` 欠損時は URL とモデルだけを復元し、API key は空欄と警告にする。
- `CFG-005`
  - `config.key` 破損時もアプリは継続し、非秘密情報だけを復元する。
- `CFG-006`
  - 旧 AEAD ラベルと旧 XOR 形式の保存データを互換復元する。
- `CFG-007`
  - 壊れた `config.json` は parse error として扱う。
- `CFG-008`
  - Config 画面では `Timeout`（秒）、`TextScale`（文字数スケール）、`Freq`（Hz）、`SoundEnabled`（true/false）を編集できる。
- `CFG-009`
  - `SoundEnabled` フィールドではスペースキーでトグル操作を行う。
- `CFG-010`
  - ゲーム設定は `String` 型として保存し、`config.json` の `game` セクションに書き込む（旧ファイルは `#[serde(default)]` で読み込み可能）。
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
  - `Config` 画面の API key 欄は平文を表示せず、実文字数と同じ長さの `*` で表示する。
- `CFG-017`
  - `SoundEnabled` は文字列入力欄ではないため、`Left` / `Right`、文字入力、`Backspace` で値を変更しない。
- `CFG-018`
  - `Timeout` は 0 から 2,147,483,647 までの整数、`TextScale` は 0 から 1,000 までの整数、`RhythmSpeed` は 1 から 5 までの整数、`Freq` は正の有限数とする。不正な値は保存時に項目名を表示して拒否する。
  - 起動時の不正値は警告し、該当項目だけを既定値に戻す。数値として読める範囲外の `RhythmSpeed` は 1 から 5 に丸める。
- `CFG-019`
  - Config 画面では `Groq` と `Game Settings` の2ブロックを端末の既定の前景色の枠線で囲む。見出しは青で表示する。
  - Config を開いたときは Groq の `API URL` にフォーカスを置く。
  - 各ブロックの上枠に見出しを表示する。設定項目の間に1行空け、最後の設定項目の直後に下枠を表示する。
- `CFG-020`
  - 旧 `config.json` の `google` を無視し、`groq` と `game` を読み込む。
  - 起動時の設定読み込みはファイルを書き換えない。次回の Config 保存時は `google` を出力しない。

## Runtime

- `RUN-001`
  - タイトルメニューは `Play with Local Generation`、`Play with GroqCloud Generation`、`Rhythm Mode`、`Practice Mode`、`Stats`、`Config` の順に中央寄せで表示する。
  - 上下キーは表示中の項目を表示順に巡回する。
  - 通常のタイトルメニューでは `q` または `Esc` で終了する。Help 表示中は `Esc` で Help を閉じる。ステータスメッセージ表示中は `q` または `Esc` でメッセージを閉じる。
- `RUN-002`
  - `Play with Local Generation` 選択時は `Local` 生成で `Loading` に遷移し、生成完了で `Typing` に進む。
- `RUN-003`
  - `Practice Mode` 選択時は `Local` 生成かつタイムアウト無効で `Loading` に遷移し、生成完了で `Typing` に進む。
- `RUN-005`
  - `Play with GroqCloud Generation` は Groq の `API URL`、`API Key`、`Model` がすべて空でない場合だけ表示し、選択時は `Groq` 生成で `Loading` に遷移し、生成完了で `Typing` に進む。
- `RUN-006`
  - `Stats` 選択時は保存済み履歴を表示するダイアログを開く。
- `RUN-007`
  - 生成失敗時は `Menu` に戻り、失敗理由を表示する。
- `RUN-008`
  - `Loading` 中に `Esc` を押すと生成要求を破棄して `Menu` に戻る。
- `RUN-009`
  - `Config` 画面の変更は保存に成功したときに適用する。`Esc` は編集を破棄し、`Backspace` はカーソル直前の文字を削除する。
- `RUN-010`
  - `Typing` 中に全文入力またはタイムアウトで `Result` に遷移する。
- `RUN-011`
  - Config で `timeout=0` に設定した通常モードは、全文入力時に `Result` に遷移し、成績を保存する。時間制限は適用しない。
- `RUN-012`
  - `Practice Mode` で開始した `Typing` は、全文入力時のみ `Result` に遷移する。
- `RUN-013`
  - 通常モードでは誤入力でも入力位置を1文字進める。`Practice Mode` では入力文字がターゲット文字と一致した場合にだけ入力位置を進める。どちらのモードでも誤入力はミス数に含める。
- `RUN-014`
  - `Typing` 中に `Esc` を押すと `Menu` に戻る。
- `RUN-015`
  - 通常モードと Practice Mode の `Result` ブロックは、空行1行、`Typed`、`Misses`、`Accuracy`、`Time`、`WPM`、`Source`、空行1行の順に表示する。
  - 全モードの `Result` 画面では、メニューへ戻る案内を枠線なしで表示する。`Enter` でタイトル画面に戻る。
- `RUN-016`
  - `Typed` は `Backspace` で減らない総入力数 `total_typed_count` を表示する。
- `RUN-017`
  - `Accuracy` は `accuracy = (total_typed_count - incorrects) / total_typed_count * 100` で算出し、小数 1 桁で表示する。
- `RUN-018`
  - `total_typed_count = 0` のまま `Result` に遷移した場合、`Accuracy` は `0.0%` と表示する。
- `RUN-019`
  - `Misses` は既存の `incorrects` をそのまま表示し、ミス修正回数や実ミス数の分離は今回の仕様に含めない。
- `RUN-020`
  - `Typing` 画面は現在 WPM の数値表示に加えて、`ratatui` の線グラフ系ウィジェットによる WPM 推移グラフを表示する。
- `RUN-021`
  - `Result` 画面は `Typed`、`Misses`、`Accuracy`、`Time`、`WPM` に加えて、セッション終了時点の WPM 推移グラフを表示する。
- `RUN-022`
  - WPM 推移グラフは各画面の本文領域と別座標に配置し、本文テキストと重ならない。
- `RUN-023`
  - WPM 推移サンプルはタイピング開始時に空で初期化し、タイピング中の再描画に合わせて更新する。
- `RUN-024`
  - `Result` 画面の WPM グラフは、Typing 中に蓄積した `wpm_history` の最終内容をそのまま表示し、結果画面専用の別履歴は持たない。
- `RUN-025`
  - 画面サイズが不足する場合でも、各画面の主要情報の可読性を優先し、グラフは縮小または簡略表示しても重なりを起こさない。
- `RUN-026`
  - `src/presentation/ui/render/typing.rs` と `src/presentation/ui/render/result.rs` を含む描画モジュールでは、`#[cfg(test)] mod tests` を通常関数より後ろ、すなわちファイル末尾へ配置し、`clippy::items_after_test_module` を発生させない。
- `RUN-027`
  - `Typing` 画面では、出題文字列上へ端末カーソルを表示しない。
- `RUN-028`
  - 現在位置表示の変更は `Typing` 画面に限定し、`Menu`、`Config`、`Loading`、`Result` の表示には影響させない。
- `RUN-029`
  - `Typing` 画面の現在入力すべき文字は `Yellow + Bold` で表示し、下線は付けない。
- `RUN-030`
  - `Typing` 画面の未来の未入力文字は `Gray` で表示する。
- `RUN-031`
  - `Typing` 画面の正答済み文字は `Green`、誤入力位置は `White` on `Red` background で表示する。
- `RUN-032`
  - `Typing` 画面では、出題文字列が改行で折り返されても現在入力すべき文字の強調が表示上の現在位置と一致する。
- `RUN-033`
  - `Typing` 画面の WPM グラフは、セッション内で高い WPM に相当する線分をオレンジで強調し、それ以外は既定の緑系配色を使う。
- `RUN-034`
  - `Typing` 中の WPM 履歴は、入力操作が発生していない区間でも最後の入力から 2 秒の猶予までは直前の WPM 推移を維持し、猶予経過後に 0 として記録する。
- `RUN-035`
  - Timed セッション完了時は WPM、Accuracy、Miss count、入力時間、生成元、モード、正解側ミス文字を `history.json` へ追記する。
  - 別の起動が保存した結果も保持する。壊れた履歴は追記前に同じディレクトリへ `history.json.corrupt-*` として退避する。保存に失敗した場合は Result に理由を表示する。
- `RUN-036`
  - Practice Mode 完了時は `history.json` へ追記しない。
- `RUN-037`
  - Result 画面には今回の成績を表示する。保存済み履歴の統計は Stats 画面で表示する。
- `RUN-038`
  - Stats 画面は保存済み履歴から自己ベスト WPM、平均 WPM、平均正確率、直近10回の WPM 推移、頻出ミス文字を成績ダッシュボードとして表示する。
- `RUN-039`
  - Stats ダイアログで `Enter` または `Esc` を押すと閉じる。タイトル画面では `Stats` の選択を維持する。
- `RUN-040`
  - `Menu` 画面の選択中項目は、項目ラベルの左に `▶︎` と空白を付けて表示する。
- `RUN-041`
  - `Menu` 画面の非選択項目は、項目ラベルの左に空白と空白を付けて表示し、ラベル開始位置を選択項目と揃える。
- `RUN-042`
  - 選択マーカーの変更は描画層に閉じ、`MenuItem`、選択順、キー入力処理、生成元選択、`Stats` / `Config` 遷移は変更しない。
- `RUN-043`
  - `Typing` 画面の `Target Text` ブロックは、出題本文の前に2行の空行を描画する。
  - `Target Text` の枠線は端末の既定の前景色で描画する。
- `RUN-044`
  - `Typing` 画面の `Target Text` ブロックは、出題本文の後に2行の空行を描画する。
- `RUN-045`
  - 出題本文が折り返しで複数行になる場合、`Target Text` ブロックは折り返し後の本文全体の後に2行の空行を描画する。
- `RUN-046`
  - `Target Text` ブロック余白変更は `src/presentation/ui/render/typing.rs` の描画層に限定し、入力処理、WPM 履歴、ヘッダー、フッター、Result / Stats 画面は変更しない。
- `RUN-047`
  - `Typing` 画面で WPM グラフを表示する場合、`Target Text` ブロックには枠線込みで最低8行を割り当て、内側に本文前2行、本文2行、本文後2行を表示できる高さを確保する。
- `RUN-048`
  - `Typing` 画面の高さが不足し、WPM グラフと `Target Text` の最低高さを両立できない場合は、WPM グラフより `Target Text` の可読性と上下余白を優先する。
- `RUN-049`
  - Typing の `WPM Trend` は枠線なしで描画する。Result の `Final WPM Trend` は薄い黄色の枠線で描画する。
  - WPM グラフは緑系の線色で描画し、高値部分をオレンジで強調する。
- `RUN-050`
  - `Menu` 画面は `Rhythm Mode` を `Practice Mode` の前に表示する。
- `RUN-051`
  - `Rhythm Mode` は `Local` 生成を使用し、GroqCloud の設定状態に依存しない。
- `RUN-052`
  - `Config` 画面の Game Settings は `RhythmSpeed` を表示し、値は文字列として編集できる。
- `RUN-053`
  - `RhythmSpeed` の使用値は 1 から 5 に丸める。不正値または空値の場合は 2 として扱う。
- `RUN-054`
  - リズムモードの入力位置は画面左端から3文字目の `^` で示す。
- `RUN-055`
  - リズムモードでは、出題文字が秒間 `RhythmSpeed` 文字ぶん右から左へ移動する。
- `RUN-056`
  - リズムモードの空白は表示間隔を作るために使用し、入力対象文字としては扱わない。
- `RUN-056a`
  - リズムモードの非空白文字は、元文字列を等間隔に並べるのではなく、文字位置と文字値から決定する可変ギャップでレーン上に配置する。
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
- `RUN-068`
  - `Menu` 画面の描画テストは、表示中メニュー項目、選択マーカー、操作ヒントが `ratatui` のテスト用バッファに含まれることを確認する。
- `RUN-069`
  - `Loading` 画面の描画テストは、現在の生成元名と待機文言がテスト用バッファに含まれることを確認する。
- `RUN-070`
  - `Stats` 画面の描画テストは、履歴がない場合のメッセージと `Enter` / `Esc` の戻り案内がテスト用バッファに含まれることを確認する。
- `RUN-071`
  - Help 表示中の Menu 入力テストは、`Enter` が通常メニュー確定として扱われず、`Esc` が Help 表示だけを閉じることを確認する。
- `RUN-072`
  - Stats 入力テストは、`Enter` と `Esc` のどちらでも `Menu` へ戻ることを確認する。
- `RUN-073`
  - Stats 画面は Best WPM、Avg WPM、Avg Accuracy、Runs を上段の KPI として表示する。
- `RUN-074`
  - Stats ダイアログはタイトル画面の中央に外枠付きで重ねる。外枠の上部に `Stats` を表示する。
  - `Recent 10 WPM` は直近最大10件を保存順の古いものから1行ずつ表示する。各数値の右に横棒を表示し、棒の開始列をそろえる。
- `RUN-075`
  - Stats 画面は頻出ミス文字を多い順に横棒グラフで表示する。
- `RUN-076`
  - 履歴が空の場合、Stats 画面に `No timed history yet` と表示する。Timed セッションを完了するよう案内も表示する。
  - 同じ端末サイズでは、履歴の有無で `Performance`、`Best WPM`、`Avg WPM`、`Avg Accuracy`、`Runs`、`Recent 10 WPM`、`Frequent Misses` の位置と前景色を変えない。
- `RUN-077`
  - Stats 画面の表示改善は `HistoryStats` の既存フィールドだけを使い、履歴保存形式と集計定義を変更しない。
- `RUN-078`
  - Stats ダイアログの右下に「 リセットする 」を表示する。前後に空白を1文字ずつ置き、前景色と背景色を反転する。
  - ボタンを左クリックした場合は確認ダイアログを重ねる。確認ダイアログは枠線だけを赤色にする。
  - 「本当に削除していいですか？」を表示する。メッセージの下に空行を1行置き、前景色と背景色を反転した `Yes` と `No` を表示する。
  - `No` を左クリックするか `Esc` を押すと、履歴を保持して Stats 画面に戻る。
  - `Yes` を左クリックすると、保存した履歴をリセットする。リセットに成功した場合は、履歴が空の場合の Stats 画面を表示する。リセットに失敗した場合は、画面に表示した履歴を保持し、失敗した理由を表示する。

## History

- `HIS-001`
  - 履歴ファイルは優先設定ディレクトリ配下の `history.json` とする。
- `HIS-002`
  - 履歴ファイルが存在しない場合は、履歴が空であるものとして扱う。
- `HIS-003`
  - 履歴ファイルが壊れている場合は、警告を返す。アプリは履歴が空であるものとして実行を続ける。
- `HIS-004`
  - よく間違える文字は正解側文字を集計する。
- `HIS-005`
  - 直近10回の推移は保存順の最新10件を古い順に表示する。
- `HIS-006`
  - 直近 WPM の横棒は、WPM を10で割り、四捨五入した個数の `■` (U+25A0) で表示する。表示幅を超える部分は切り詰める。
- `HIS-007`
  - Stats 画面のミス文字横棒グラフは `frequent_mistakes` 内の最大 count を基準に相対的な長さを決める。
- `HIS-008`
  - Google AI Studio でプレイした過去の履歴も Stats に集計する。
- `HIS-009`
  - リセット時は `history.json` の内容を空の JSON 配列に置き換える。追記と同じファイルロックを使用する。設定ファイルと履歴の破損時に作成した退避ファイルを保持する。

## Sentence Generation

- `GEN-001`
  - `Local` 生成はサンプルテキストから空でない文字列を返す。
- `GEN-003`
  - Groq は設定不足時に `io::Error` を返す。
- `GEN-004`
  - 応答文字列は ASCII ベースへ正規化し、目標文字数で切り詰める。
- `GEN-005`
  - Groq のプロンプトは、リクエストごとに異なる variation seed と日常的な場面カテゴリを含める。
- `GEN-006`
  - Groq のリクエスト本文では出力トークン上限の指定を省略する。

## Test Entry Points

- `cargo test`
  - 端末復元が画面、マウス捕捉、カーソルを戻すコマンドを出力し、書き込み失敗を呼び出し元へ返すこと（Unix）
  - `config`
  - `runtime`
  - `usecase::generate_sentence`
  - `usecase::wpm`
  - `domain::entity`
  - accuracy 計算追加後の指標ロジック
  - `timeout=0` の通常モードと Practice Mode の区別
  - タイトル画面の `Practice Mode` 選択時の開始条件
  - 通常モードと Practice Mode の入力判定、および `Esc` のメニュー復帰
  - WPM 履歴の初期化と更新
  - 履歴保存と統計集計
  - Stats メニュー遷移
  - `Typing` 画面で WPM グラフ領域と出題文字列領域が分離されること
  - `Result` 画面で最終 WPM グラフが表示されること
  - WPM グラフの高値強調と無入力区間の 0 化
  - `src/presentation/ui/render/typing.rs` で `cargo clippy` の `items_after_test_module` 警告が発生しないこと
  - `Typing` 画面で出題文字列上へ端末カーソルが描画されないこと
  - `Typing` 画面の現在入力すべき文字が `Yellow + Bold` で描画されること
  - `Typing` 画面の未来の未入力文字が `Gray` で描画されること
  - 長い出題文字列が複数行に折り返されても現在文字の強調が入力位置と一致すること
  - `Menu` 画面の選択中項目が `▶︎` で描画されること
  - `Target Text` ブロックで出題本文の上下に2行ずつ空行が描画されること
  - `Target Text` の出題本文が複数行に折り返されても、本文後の2行空行が維持されること
  - Typing の WPM Trend に枠線がなく、Result の Final WPM Trend の枠線は薄い黄色で描画されること
  - Config 画面の文字入力がカーソル位置へ挿入されること
  - Config 画面の左右キーが入力位置を範囲内で移動すること
  - Config 画面の Backspace がカーソル直前の文字を削除すること
  - Config 画面の API key 欄が同長マスク表示でカーソル座標を算出すること
  - `Menu` 画面に `Rhythm Mode` が表示されること
  - リズムモードが外部 API 設定なしで Local 生成から開始できること
  - `RhythmSpeed` が 1 から 5 の範囲に制限されること
  - リズムモードの表示文字列で空白が入力対象にならないこと
  - リズムモードで `^` を通過した文字が表示されないこと
  - リズムモード中に直近判定、Miss 数、Hit+OK 数が表示されること
  - リズムモード中に `^` 付近にも直近判定が表示されること
  - リズムモード中に 2 以上のコンボが `^` 付近へ表示されること
  - リズムモード中に Miss でコンボが 0 に戻ること
  - リズムモードの結果が通常モードの WPM 履歴と分離されること
  - `Menu`、`Loading`、`Stats` の描画結果が `ratatui` のテスト用バッファに主要文言を出力すること
  - Help 表示中の Menu 入力が通常の確定操作を実行しないこと
  - `Stats` 画面の `Enter` / `Esc` が Menu へ戻ること
  - `Stats` 画面に KPI、Recent 10 WPM、Frequent Misses、戻り操作案内が描画されること
  - 履歴が空の場合、`Stats` 画面に履歴がないことを伝えるメッセージと、タイトル画面へ戻る方法が表示されること

## Tooling

- `TOOL-001`
  - `Cargo.toml` の `[lints.clippy]` は Cargo が読み込める形式を維持する。
- `TOOL-002`
  - VS Code の TOML スキーマ検証が Cargo の lint テーブルを誤検出する場合は、manifest の lint 強度を下げずにエディタ検証設定で解消する。
- `TOOL-003`
  - 診断解消後も `cargo metadata --no-deps --format-version 1` で manifest が読めることを確認する。
- `TOOL-004`
  - Stop hook の検証対象は `*.rs`、`Cargo.toml`、`Cargo.lock`、`build.rs`、`rust-toolchain`、`rust-toolchain.toml`、`.cargo/**` とする。
- `TOOL-005`
  - 対象ファイルの tracked / untracked の内容から fingerprint を算出し、最後に build まで成功した fingerprint と一致する場合は検証を省略する。
- `TOOL-006`
  - check 成功時の fingerprint と Stop 時点の fingerprint が異なる場合、build を実行せず check を再実行する。
- `TOOL-007`
  - Codex と Copilot の hook 設定は dispatcher を介さず、PreToolUse は `pre_tool_guard.sh`、Stop は `verify_pipeline.sh` を直接実行する。
- `TOOL-008`
  - ソースビルドには Rust 1.100 以上を必要とする。開発環境、CI、Dev Container は最新版へ追従し、ツールチェーンのバージョンは固定しない。
- `TOOL-009`
  - Cargo の `unused_dependencies` lint を `deny` に設定する。

## Release Automation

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
  - GitHub Release 作成は matrix job ではなく、全成果物を収集する単一 job で実行する。
- `REL-007`
  - Release tag は `v<version>` とする。
- `REL-008`
  - 配布成果物名は version と target triple を含む。
- `REL-009`
  - リリースノートは Markdown ファイルとして生成し、version、変更履歴、成果物一覧を含める。
- `REL-010`
  - `softprops/action-gh-release` は生成済みリリースノートを `body_path` として受け取り、収集済み成果物を添付する。

### GitHub Release の保持件数

[Issue #177](https://github.com/tkumata/rtyping/issues/177) は GitHub Release の増加を抑えるため、最新 10 件の保持を求めている。

- `REL-011`（必須）
  - `version-check.yml` は Release 作成ステップの成功後に、公開済み Release を公開日時の降順で並べる。
  - ワークフローは公開済みのプレリリースを保持件数に含める。ドラフトは保持件数と削除対象から除外する。
  - ワークフローは先頭の 10 件を保持し、11 件目以降の Release と添付ファイルを削除する。
  - ワークフローは削除対象の Release に対応する Git タグを保持する。
  - 一覧取得に失敗した場合、ワークフローは削除を開始せず、ジョブを失敗として報告する。
  - 削除に失敗した場合、ワークフローはジョブを失敗として報告する。

#### 受け入れ条件と検証

- 公開済み Release が 10 件以下の場合、削除対象は 0 件になる。
- 公開済み Release が 11 件以上の場合、公開日時が新しい順で 11 件目以降が削除対象になる。
- 一覧が複数ページに分かれる場合も、全ページから最新 10 件を選ぶ。
- 取得失敗時の削除件数は 0 件となる。削除失敗時はジョブの結果が失敗となる。
- 模擬データと模擬 API で対象選定、削除の呼び出し、失敗時の挙動を確認する。
- GitHub 上の保持件数は、変更反映後に最初の Release が作成された時点で確認する。

## Frequent Misses の文字変更（承認済み・実表示未確認）

- 対象仕様：`RUN-075`、`RUN-077`、`HIS-007`。ユーザ承認に基づき横棒文字を変更した。実端末での受け入れ確認は未実施。
- 変更前：横棒は `█` を連続させ、最大件数に対する比率を24文字へ換算して切り上げ、最小1文字を表示していた。
- 動作：四角の数を決める計算はそのままに、横棒だけを `■`（U+25A0）へ置換する。文字間の空白や variation selector は追加しない。
- 比率の例：最大件数24の場合、件数1は `■`、件数12は12個、件数24は24個。文字ラベル、件数、横棒の前の区切り、既存スタイルは維持する。
- 境界条件：履歴なしの表示を維持する。既存の狭い画面でのレイアウトは変更せず、文字変更による追加の表示切れや他の文字との重なりを確認する。
- 互換性の根拠：`■` は Unicode の East Asian Width が `A`（Ambiguous）の文字であり、端末やフォントにより幅の扱いが変わり得る。Unicode の分類だけでは隙間・端末表示幅を保証できない。[文字幅データ](https://www.unicode.org/Public/17.0.0/ucd/EastAsianWidth.txt)、[UAX #11](https://www.unicode.org/reports/tr11/)

### 受け入れ条件・検証

- 自動検証：既存の描画バッファテストに横棒の最小・中間・最大の例を加え、`■` の個数、ラベルと件数、隣接行の整列を確認する。ソース文字列の検索だけをテストにしない。
- 実装後の既定検証：`make check`、`make build`。
- 実表示：macOS / Linux / Windows で端末名・バージョン、フォント名、画面サイズを記録し、通常幅と狭い幅で四角の隙間、文字欠落、列ずれ、追加の表示切れを確認する。
- 自動検証だけで実表示を成功扱いしない。Linux / Windows が未確認の場合、クロスプラットフォームの受け入れ条件は未達成として残す。
- 実端末で四角が接する、または幅がずれる場合は、文字置換案を受け入れ済みにせず、確認結果に基づき案を見直す。

### Open Questions

- Linux / Windows で受け入れ確認に使用する端末・フォントの組み合わせはどれか。macOS を含め現在は実表示未確認。
