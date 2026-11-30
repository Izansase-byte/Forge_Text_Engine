# Anvil

Anvil is a terminal editor fully written in rust.

# From the REPO
cargo run -p editor -- editor/test.txt

# From the file folder with the Forge binary
./forge ejemplo.txt

# Forge Text Engine

The Forge Text Engine is the text engine behind this editor It's also fully written in Rust.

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
cargo run -p editor -- editor/test.txt
```

You can change `editor/test.txt` into any route to a txt file if you want.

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

Forge edits one file per session right now and the clipboard is local.

