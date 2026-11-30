# Anvil

Anvil is a terminal text editor written in Rust and powered by Forge Text Engine.

## Run a release binary

Download and extract the archive for your platform from [GitHub Releases](https://github.com/Izansase-byte/Forge_Text_Engine/releases). Open an existing UTF-8 file with `./anvil example.txt` on macOS or Linux, or `./anvil.exe example.txt` in PowerShell.

## Features

- Open and edit an existing UTF-8 text file.
- Insert and delete characters and lines.
- Move the cursor with the arrow keys.
- A status bar with file selected,line and column.
- Saving changes to the original file with ctrl + s.
- Warning when trying to leave a file unsaved.

## Run from source

You need

- Rust
- Cargo

From the repo root run then:

```
cargo run -p Anvil -- Anvil/test.txt
```

You can change `Anvil/test.txt` to the path of any existing UTF-8 text file if you want.

## Controls

| Key | Action |
| --- | --- |
| Arrow keys | Move the cursor |
| Shift + Arrow keys| Select text|
| Home / End| Move to the start or end of the current line|
| Enter | Insert new lines |
| Backspace | Delete to the left of the cursor or delete the line and adds it to the upper one |
| Delete| Deletes to the right of the cursor|
| Esc | Exit without changes or see a warning |
| Ctrl+S | Saves the current file |
| Ctrl+C / Ctrl+X / Ctrl+V | Copy,cut or paste with an internal clipboard|
| Ctrl+Z / Ctrl+Y| Undo or redo an edit|
| Ctrl+F| Open search. Press Enter to cycle trough matches and return to the current match and editing with Esc|

## Future adds and current limitations

Anvil edits one file per session and uses an internal clipboard.

