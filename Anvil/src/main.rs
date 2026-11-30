use crossterm::cursor::MoveTo;
use crossterm::event::{self, Event, KeyCode, KeyModifiers};
use crossterm::terminal::{self, Clear, ClearType};
use forge_text_engine::{Position,TextBuffer};
use std::{env, fs, io};
use crossterm::style::{Print, Stylize};

fn main() {
    let file = match env::args().nth(1) {
        Some(file) => file,
        None => {
            eprintln!("No file path provided");
            return;
        }
    };

    let contents = match fs::read_to_string(&file) {
        Ok(contents) => contents,
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        Err(error) => {
            eprintln!("Could not open {file}: {error}");
            return;
        }
    };
    let mut buffer = TextBuffer::from_text(&contents);
    let mut searching = false;
    let mut query = String::new();
    let mut selected_match: Option<usize> = None;
    let mut dirty = false;
    let mut quit_pending = false;
    let mut message = String::new();
    let mut first_visible_line = 0_usize;
    let mut first_visible_column = 0_usize;
    let mut undo_stack: Vec<(String, Position)> = Vec::new();
    let mut redo_stack: Vec<(String, Position)> = Vec::new();
    let mut selection_anchor: Option<Position> = None;
    let mut clipboard = String::new();

    if let Err(error) = terminal::enable_raw_mode() {
        eprintln!("Could not enable terminal raw mode: {error}");
        return;
    }

    fn render(
        buffer: &TextBuffer,
        file: &str,
        searching: bool,
        query: &str,
        message: &str,
        first_visible_line: &mut usize,
        first_visible_column: &mut usize,
        selection_anchor: &mut Option<Position>,
    ) -> io::Result<()> {



        let text = buffer.to_text();

        let (width, height) = terminal::size()?;

        if height < 3 || width < 2 {
            return crossterm::execute!(io::stdout(), Clear(ClearType::All));
        }

        let visible_columns = usize::from(width) - 1;

        if height < 3 {
            return crossterm::execute!(io::stdout(), Clear(ClearType::All));
        }

        let status_row = height - 2;
        let message_row = height - 1;

        let position = buffer.position();
        let visible_rows = usize::from(status_row);

        if position.line < *first_visible_line {
            *first_visible_line = position.line;
        } else if position.line - *first_visible_line >= visible_rows {
            *first_visible_line = position.line - (visible_rows - 1);
        }

        if position.column < *first_visible_column {
            *first_visible_column = position.column;
        } else if position.column - *first_visible_column >= visible_columns {
            *first_visible_column = position.column - (visible_columns - 1);
        }

        let selection = selection_anchor.map(|anchor| {
            let a = (anchor.line, anchor.column);
            let b = (position.line, position.column);
            a.min(b)..a.max(b)
        });

        let visible_text = text
            .split("\n")
            .enumerate()
            .skip(*first_visible_line)
            .take(usize::from(status_row))
            .map(|(line_index, line)| {
                let mut rendered_line = String::new();

                for (column_index, character) in line
                    .chars()
                    .enumerate()
                    .skip(*first_visible_column)
                    .take(visible_columns)

                {
                    let coordinate = (line_index, column_index);
                    if selection.as_ref().is_some_and(|range| range.contains(&coordinate)) {
                        rendered_line.push_str(&character.to_string().reverse().to_string());
                    } else {
                        rendered_line.push(character);
                    }
                }

                rendered_line

            })
            .collect::<Vec<_>>()
            .join("\r\n");


        let position = buffer.position();
        let status = if searching {
            format!("Search: {query}  (Enter: jump, Esc: cancel)")
        } else {
            format!(
                "File: {file} | Ln {}, Col {} | Ctrl+F: search | Ctrl+S: save | Esc: quit",
                position.line + 1,
                position.column + 1
            )
        };



        let (column, row) = if searching {
            (
                "search: ".len() + query.chars().count(),
                usize::from(status_row),
            )
        } else {
            (
                position.column - *first_visible_column,
                position.line - *first_visible_line
            )
        };

        let cursor_column = column.min(visible_columns) as u16;

        let status: String = status.chars().take(visible_columns).collect();
        let message: String = message.chars().take(visible_columns).collect();

        crossterm::execute!(
            io::stdout(),
            Clear(ClearType::All),
            MoveTo(0, 0),
            Print(visible_text),
            MoveTo(0, status_row),
            Print(&status),
            MoveTo(0, message_row),
            Print(message),
            MoveTo(cursor_column, row as u16)
        )
    }

    'editor: loop {
        if let Err(error) = render(&buffer, &file, searching, &query, &message,&mut first_visible_line,&mut first_visible_column,&mut selection_anchor) {
            message = format!("{error}");
            break;
        }
        message.clear();

        let event = match event::read() {
            Ok(event) => event,
            Err(error) => {
                message = format!("Keyboard error: {error}");
                break;
            }
        };
        let Event::Key(key) = event else {
            continue;
        };

        if key.code != KeyCode::Esc {
            quit_pending = false;
        }

        // Search mode consumes its own keys so Enter, Backspace, and typed
        // characters cannot accidentally edit the document.
        if searching {
            match key.code {
                KeyCode::Esc => {
                    searching = false;
                    query.clear();
                }
                KeyCode::Enter => {
                    let matches = buffer.find_all(&query);

                    if matches.is_empty() {
                        message = format!("No matches for \"{query}\"");
                    } else {
                        let next = selected_match.map_or(0, |index| (index + 1) % matches.len());
                        let position = matches[next];

                        buffer.change_position(position.line, position.column);
                        selected_match = Some(next);
                        message = format!("Match {} of {}", next + 1, matches.len());
                    }
                }
                KeyCode::Backspace => {
                    query.pop();
                    selected_match = None;
                }
                KeyCode::Char(character)
                    if !key.modifiers.contains(KeyModifiers::CONTROL)
                        && !key.modifiers.contains(KeyModifiers::ALT) =>
                {
                    query.push(character);
                    selected_match = None;
                }
                _ => {}
            }
            continue;
        }

        if key.modifiers.contains(KeyModifiers::CONTROL) {
            match key.code {

                KeyCode::Char('a') | KeyCode::Char('A') => {
                    selection_anchor = Some(Position { line: 0, column: 0 });
                    buffer.change_position(usize::MAX, usize::MAX);
                    continue;
                }

                KeyCode::Char('x') | KeyCode::Char('X') => {
                    let cursor = buffer.position();

                    if let Some(anchor) = selection_anchor {
                        if let Some(text) = buffer.text_range(anchor, cursor) {
                            undo_stack.push((buffer.to_text(), cursor));
                            clipboard = text;
                            buffer.delete_range(anchor,cursor);
                            selection_anchor = None;
                            redo_stack.clear();
                            dirty = true;

                        }
                    }
                    continue;
                }

                KeyCode::Char('v') | KeyCode::Char('V') => {
                    if !clipboard.is_empty() {
                        let cursor = buffer.position();
                        undo_stack.push((buffer.to_text(), cursor));

                        if let Some(anchor) = selection_anchor.take() {
                            buffer.delete_range(anchor, cursor);
                        }

                        buffer.insert_text(&clipboard);
                        redo_stack.clear();
                        dirty = true;
                    }
                    continue;
                }

                KeyCode::Char('c') | KeyCode::Char('C') => {
                    if let Some(text) = selection_anchor
                        .and_then(|anchor| buffer.text_range(anchor, buffer.position()))
                    {
                        clipboard = text;
                        message = format!("Copied: {} characters", clipboard.chars().count());
                    } else {
                        message = "No text selected".to_string();
                    }
                    continue;
                }

                KeyCode::Char('f') | KeyCode::Char('F') => {
                    query.clear();
                    selected_match = None;
                    selection_anchor = None;
                    searching = true;
                    continue;
                }
                KeyCode::Char('s') | KeyCode::Char('S') => {
                    match fs::write(&file, buffer.to_text()) {
                        Ok(()) => {
                            dirty = false;
                            message = "Saved".to_string();
                        }
                        Err(error) => message = format!("Save failed: {error}"),
                    }
                    continue;
                }
                KeyCode::Char('z') | KeyCode::Char('Z') => {
                    if let Some((text, position)) = undo_stack.pop() {
                        redo_stack.push((buffer.to_text(), buffer.position()));
                        buffer = TextBuffer::from_text(&text);
                        buffer.change_position(position.line, position.column);
                        selection_anchor = None;
                        dirty = true;
                    }
                    continue;
                }
                KeyCode::Char('y') | KeyCode::Char('Y') => {
                    if let Some((text, position)) = redo_stack.pop() {
                        undo_stack.push((buffer.to_text(), buffer.position()));
                        buffer = TextBuffer::from_text(&text);
                        buffer.change_position(position.line, position.column);
                        selection_anchor = None;
                        dirty = true;
                    }
                    continue;
                }
                KeyCode::Home => {
                    selection_anchor = None;
                    buffer.change_position(0, 0);
                    continue;
                }
                KeyCode::End => {
                    selection_anchor = None;
                    buffer.change_position(usize::MAX, usize::MAX);
                    continue;
                }
                _ => continue,
            }
        }


        match key.code {
            KeyCode::PageUp | KeyCode::PageDown => {
                if let Ok((_, height)) = terminal::size() {
                    let page = usize::from(height.saturating_sub(2)).max(1);
                    let cursor = buffer.position();
                    let target_line = match key.code {
                        KeyCode::PageUp => cursor.line.saturating_sub(page),
                        _ => cursor.line.saturating_add(page),
                    };

                    selection_anchor = None;
                    buffer.change_position(target_line, cursor.column);
                }
            }

            KeyCode::Esc => {
                if !dirty || quit_pending {
                    break 'editor;
                }
                quit_pending = true;
                message =
                    "Unsaved changes. Esc again to discard, Ctrl+S to save.".to_string();
            }
            KeyCode::Enter | KeyCode::Backspace | KeyCode::Delete => {
                let text_before = buffer.to_text();
                let position_before = buffer.position();

                let selection = selection_anchor
                    .take()
                    .filter(|anchor| *anchor != position_before );

                match (key.code, selection) {
                    (KeyCode::Backspace | KeyCode::Delete, Some(anchor)) => {
                        buffer.delete_range(anchor, position_before);
                    }
                    (KeyCode::Enter, _) => buffer.insert_newline(),
                    (KeyCode::Backspace, _) => buffer.backspace(),
                    (KeyCode::Delete, _) => buffer.delete_char(),
                    _ => unreachable!(),
                }

                if buffer.to_text() != text_before {
                    undo_stack.push((text_before, position_before));
                    redo_stack.clear();
                    dirty = true;
                }
            }

            KeyCode::Left | KeyCode::Right | KeyCode::Up | KeyCode::Down => {
                if key.modifiers.contains(KeyModifiers::SHIFT) {
                    if selection_anchor.is_none() {
                        selection_anchor = Some(buffer.position());
                    }

                } else {
                    selection_anchor = None;
                }

                match key.code {
                    KeyCode::Left => buffer.move_left(),
                    KeyCode::Right => buffer.move_right(),
                    KeyCode::Up => buffer.move_up(),
                    KeyCode::Down => buffer.move_down(),
                    _ => unreachable!(),
                }

                if let Some(anchor) = selection_anchor {
                    let cursor = buffer.position();
                    message = format!(
                        "Selection: {}:{} -> {}:{}",
                        anchor.line + 1,
                        anchor.column + 1,
                        cursor.line + 1,
                        cursor.column + 1
                    );
                }
            }

            KeyCode::Home => {
                selection_anchor = None;
                let position = buffer.position();
                buffer.change_position(position.line, 0);
            }
            KeyCode::End => {
                selection_anchor = None;
                let position = buffer.position();
                buffer.change_position(position.line, usize::MAX);
            }
            KeyCode::Char(character)
                if !key.modifiers.contains(KeyModifiers::ALT)
                    && !key.modifiers.contains(KeyModifiers::SUPER) =>
            {
                undo_stack.push((buffer.to_text(), buffer.position()));

                if let Some(anchor) = selection_anchor.take() {
                    let cursor = buffer.position();
                    buffer.delete_range(anchor, cursor);
                }

                buffer.insert_char(character);
                redo_stack.clear();
                dirty = true;
            }
            _ => {}
        }
    }

    if let Err(error) = terminal::disable_raw_mode() {
        eprintln!("Could not restore terminal mode: {error}");
    }
    if !message.is_empty() {
        eprintln!("{message}");
    }
}
