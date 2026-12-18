---
title: RTYPING(1)
---

# NAME

**rtyping** - practice typing in a terminal

# SYNOPSIS

**rtyping**

# DESCRIPTION

Choose *Practice Mode* for accuracy, *Rhythm Mode* to type in time, or a play mode to measure speed and accuracy.

# Keyboard Shortcuts

## Title Screen

- **Up / Down**: Select visible title menu entries. `Rhythm Mode` is always available. `Play with GroqCloud Generation` appears only when both the GROQ_API_KEY environment variable and the Model in Config are set.
- **Enter**: Confirm selection
- **h**: Show/Hide this help
- **Up / Down**: Scroll help text (when visible)
- **q**: Quit from the title menu
- **Esc**: Quit (or close help)
- **Ctrl+c**: Quit

## Config Screen

- **Up / Down**: Move focused field
- **Backspace**: Delete last character
- **Space**: Toggle `SoundEnabled`
- **Enter**: Save configuration
- **Esc**: Discard edits and return to the title screen

## Rhythm Mode

- Type non-space characters when they reach the `^` mark
- The header shows the latest `Hit`, `OK`, or `Miss` judgement
- The header shows live `Miss` and `Hit+OK` counts
- The latest judgement also appears near the `^` mark
- Current combo appears near the `^` mark from `2 Combo!!`
- Spaces are timing gaps and are not typed
- `RhythmSpeed` controls the flow speed from `1` to `5` characters per second

## Typing Screen

- In normal play, incorrect keystrokes advance one character. In Practice Mode, only a correct keystroke advances.
- **Backspace**: Delete last character
- **Esc**: Return to title screen
- **Ctrl+c**: Quit

## Result Screen

- Review the current session result
- **Enter**: Return to title screen

## Stats Dialog

- Review saved Timed history as a KPI row, a recent WPM mini graph, and frequent miss bars
- **Enter / Esc**: Close the dialog and keep `Stats` selected

# Tips

- Focus on accuracy over speed
- WPM = (typed chars - misses) / (5 \* time / 60)
