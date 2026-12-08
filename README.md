# R-Typing

R-Typing is a terminal-based typing game built with Rust. It provides a TUI powered by `ratatui` and `crossterm`, real-time WPM feedback, optional audio, and multiple text generation sources.

The game starts from a title menu where you can choose a generation source and play mode. All settings are configured through the in-app Config screen and saved to disk.

Typing

![sample3](./docs/screenshot-03.png)

Result

![sample4](./docs/screenshot-04.png)

## Features

- Terminal UI with title menu, config screen, typing screen, result screen, and Stats dialog
- Real-time WPM, timer, typed character count, and miss count
- Timed history dashboard with best WPM, average WPM, average accuracy, recent WPM trend, and frequent missed characters
- Practice Mode and normal play with an optional time limit
- Rhythm mode with right-to-left moving characters and separate rhythm results
- Optional BGM and typing feedback sound (configured in-app, saved to disk)
- Local text generation with a 4-gram Markov chain
- Remote text generation through GroqCloud
- All settings and timed history saved under `~/.config/rtyping/`

## Run

```shell
# Start normally and choose a provider from the title menu
cargo run
```

## Build and install and run

Building from source requires Rust 1.100 or later. Development follows the latest stable Rust; the toolchain is not pinned.

Install Pandoc and GNU groff before building. On macOS, use `brew install pandoc groff`. On Debian or Ubuntu, use `sudo apt-get install pandoc groff`. The built executable includes the formatted help and runs without either tool.

```shell
cargo install --path .
~/.cargo/bin/rtyping
```

## Title Menu

- Menu entries:
  - `Play with Local Generation`
  - `Play with GroqCloud Generation` (shown only when Groq `API URL`, `API Key`, and `Model` are all configured)
  - `Rhythm Mode`
  - `Practice Mode`
  - `Stats`
  - `Config`
- `Up / Down`: move between the visible menu entries
- `Enter`: confirm selection
- `h`: open or close help
- `q`: quit from the title menu
- `Esc`: quit or close help
- `Ctrl+c`: quit
- The selected entry is marked with `▶︎`

## Config Screen

The `Config` screen lets you edit Groq and game settings. The Groq fields are:

- `API URL`
- `API Key`
- `Model`

Game Settings:

- `Timeout` – timer duration in seconds (`0` = no time limit for normal play)
- `TextScale` – target text length scale (`0` to `1000`)
- `RhythmSpeed` – rhythm mode speed in characters per second (`1` to `5`, default `2`)
- `Freq` – typing sound frequency in Hz
- `SoundEnabled` – `true` / `false`

Controls:

- `Up / Down`: move focus
- `Left / Right`: move the input cursor inside the focused text field
- Character keys: insert at the current cursor position
- `Backspace`: delete the character before the cursor
- `Space`: toggle `SoundEnabled`
- `Enter`: save configuration
- `Esc`: discard edits and return to the title screen

The Groq API key stays masked while editing, with one mask character per stored character.

Saved files:

- `~/.config/rtyping/config.json`
- `~/.config/rtyping/config.key`
- `~/.config/rtyping/history.json`

`config.json` stores encrypted API key data. The encryption key is stored separately in `config.key`. On upgrade, the app loads your Groq and game settings. Your next Config save writes the file without the retired Google AI Studio settings.

`history.json` stores completed normal-mode results, including when the time limit is set to zero. Practice Mode results are not saved to history.

## Typing Screen

Incorrect keystrokes advance one character in normal play. In Practice Mode, only a correct keystroke advances.

The `Target Text` block keeps two blank lines above and two blank lines below the target text, including when the text wraps across multiple lines.

The typing cursor is hidden on the target text. The current target character is yellow and bold, future characters are gray, correct typed characters are green, and mistakes are shown as white text on a red background.

The WPM trend block uses a light yellow border while keeping the graph line colors unchanged.

## Rhythm Mode

`Rhythm Mode` starts a rhythm session with locally generated text.

Characters move from right to left. The typing position is the `^` mark at the third character from the left edge. Type a non-space character when it reaches that mark. Spaces are timing gaps only and are not typed. Non-space characters are placed with variable gaps, not at a fixed interval.

The rhythm header shows the latest judgement as `Hit`, `OK`, or `Miss`, plus live `Miss` and `Hit+OK` counts. The latest judgement also appears near the `^` mark when timing feedback updates. Consecutive `Hit` and `OK` judgements appear near the `^` mark from `2 Combo!!`, and any `Miss` resets the combo.

`RhythmSpeed` controls the flow speed in characters per second. Values outside `1` to `5` fall back into the supported range, and invalid values use `2`.

Rhythm results are separate from normal typing results and show typed, correct, hit, ok, miss, and accuracy. Rhythm sessions are not saved to timed history.

## Result and Stats

The `Result` screen shows the current session summary:

- Typed characters
- WPM and final WPM trend
- Accuracy
- Miss count
- Elapsed input time
- Generation source

For rhythm sessions, the `Result` screen shows typed, correct, hit, ok, miss, and accuracy.

For timed sessions, the result is saved to `~/.config/rtyping/history.json`.

Press `Enter` to return to the title screen.

Select `Stats` in the title menu to open a bordered dialog with the saved Timed history:

- KPI row for Best WPM, Avg WPM, Avg Accuracy, and Runs
- Recent 10-run WPM values with a mini graph
- Frequent missed characters with horizontal bars

- `Enter / Esc`: close the dialog and keep `Stats` selected

## GroqCloud

- `API URL` should be the full chat completions endpoint you want to call
- `Model` is sent in the request body
- `API Key` is sent as a bearer token
- The prompt includes a per-request variation seed so repeated starts do not send identical instructions

## Text Length

The generated target text length is controlled by `TextScale` in the Config screen. The current implementation uses roughly `text_scale * 5` characters for both local and remote generation. Remote text is normalized and trimmed by the app, so the final target text does not exceed that character count.

## Development

```shell
make check
make build
```

The test suite includes unit tests, runtime input state-transition tests, and `ratatui` buffer rendering tests for core TUI screens. Rendering tests focus on stable screen text and navigation affordances rather than full snapshot output.

## Release Automation

When the package version in `Cargo.toml` is updated and pushed to `main`, `version-check.yml` runs the release process.

- Release tags follow the `v<version>` format.
- Run `make check` and `make build` before creating a release.
- Collect Linux and macOS release builds as GitHub Actions artifacts.
- Create a GitHub Release only once in a single job.
- Include the version, changelog, and list of distribution artifacts in the release notes.

## License

R-Typing's own code is available under the [MIT License](LICENSE). Third-party dependencies retain their respective licenses. GitHub Releases that include [MPL 2.0](https://www.mozilla.org/en-US/MPL/2.0/) dependencies provide their corresponding source code in `mpl-2.0-sources.tar.gz`. The release build and source archive use the versions recorded in the same `Cargo.lock`.

## Cross Compilation

For Apple silicon macOS:

```shell
rustup target add aarch64-apple-darwin
cargo build --release --target=aarch64-apple-darwin
```

For Windows x86_64 GNU:

```shell
rustup target add x86_64-pc-windows-gnu
cargo build --release --target=x86_64-pc-windows-gnu
```
