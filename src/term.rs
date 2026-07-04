use std::io::{Write, stdout};

pub struct SearchCfg {
    pub forward_format: String,
    pub backward_format: String,
}

use crossterm::event::KeyCode;
use crossterm::{
    cursor,
    event::{self, Event, KeyEvent, KeyModifiers},
    execute,
    terminal::{Clear, ClearType, enable_raw_mode},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SearchDirection {
    Backward,
    Forward,
}

pub fn run_search(items: Vec<String>, cfg: SearchCfg) -> Option<String> {
    let mut query = String::new();
    let mut cursor_idx = 0usize;
    let mut index = 0usize;
    let mut direction = SearchDirection::Backward;
    let mut out = stdout();

    let (width, _) = crossterm::terminal::size().expect("failed to get terminal size");

    enable_raw_mode().expect("failed to enable raw mode");

    loop {
        let current_item = if query.is_empty() {
            ""
        } else {
            match direction {
                SearchDirection::Backward => items
                    .iter()
                    .filter(|cmd| cmd.contains(&query))
                    .nth(index)
                    .map(|s| s.as_str())
                    .unwrap_or("<no match>"),
                SearchDirection::Forward => items
                    .iter()
                    .rev()
                    .filter(|cmd| cmd.contains(&query))
                    .nth(index)
                    .map(|s| s.as_str())
                    .unwrap_or("<no match>"),
            }
        };

        let width = width as usize;
        let prefix_label = match direction {
            SearchDirection::Backward => cfg.backward_format.as_str(),
            SearchDirection::Forward => cfg.forward_format.as_str(),
        };
        let prefix = format!("{}`{}`: ", prefix_label, query);
        let available_space = width.saturating_sub(prefix.len());

        let display_item = if current_item.len() > available_space {
            format!("{}...", &current_item[..available_space.saturating_sub(3)])
        } else {
            current_item.to_string()
        };

        execute!(out, Clear(ClearType::CurrentLine)).expect("failed to clear current line");

        write!(out, "\r{}{}", prefix, display_item).expect("failed to write prompt");

        if let Ok((_, row)) = cursor::position() {
            let query_chars_before_cursor = query[..cursor_idx].chars().count();

            let prefix_offset = prefix_label.chars().count() + 1;
            let target_col = (prefix_offset + query_chars_before_cursor) as u16;

            execute!(out, cursor::MoveTo(target_col, row)).expect("failed to move cursor");
        }

        out.flush().expect("failed to flush stdout");

        let event = event::read().expect("failed to read terminal event");

        if let Event::Key(KeyEvent {
            code, modifiers, ..
        }) = event
        {
            let ctrl = modifiers.contains(KeyModifiers::CONTROL);
            let alt = modifiers.contains(KeyModifiers::ALT);

            match (code, ctrl, alt) {
                // --- query editing ---
                (KeyCode::Char(c), false, false) => {
                    query.insert(cursor_idx, c);
                    cursor_idx += c.len_utf8();
                    index = 0;
                }
                (KeyCode::Backspace, ..) => {
                    if cursor_idx > 0
                        && let Some((prev_idx, _)) = query[..cursor_idx].char_indices().next_back()
                    {
                        query.remove(prev_idx);
                        cursor_idx = prev_idx;
                        index = 0;
                    }
                }
                (KeyCode::Char('w'), true, _) => {
                    delete_word_left(&mut query, &mut cursor_idx);
                    index = 0;
                }
                (KeyCode::Char('u'), true, _) => {
                    delete_left(&mut query, &mut cursor_idx);
                    index = 0;
                }

                // --- cursor movement ---
                (KeyCode::Left, false, false) | (KeyCode::Char('b'), true, false) => {
                    if let Some((prev_idx, _)) = query[..cursor_idx].char_indices().next_back() {
                        cursor_idx = prev_idx;
                    }
                }
                (KeyCode::Right, false, false) | (KeyCode::Char('f'), true, false) => {
                    if let Some((next_idx, _)) = query[cursor_idx..].char_indices().nth(1) {
                        cursor_idx += next_idx;
                    } else if cursor_idx < query.len() {
                        cursor_idx = query.len();
                    }
                }
                (KeyCode::Left, true, false) | (KeyCode::Char('b'), false, true) => {
                    if let Some((prev_idx, _)) = query[..cursor_idx].char_indices().next_back() {
                        cursor_idx = prev_idx;
                    }
                }
                (KeyCode::Right, true, false) | (KeyCode::Char('f'), false, true) => {
                    if let Some((next_idx, _)) = query[cursor_idx..].char_indices().nth(1) {
                        cursor_idx += next_idx;
                    } else if cursor_idx < query.len() {
                        cursor_idx = query.len();
                    }
                }
                (KeyCode::Home, ..) | (KeyCode::Char('a'), true, _) => {
                    cursor_idx = 0;
                }
                (KeyCode::End, ..) | (KeyCode::Char('e'), true, _) => {
                    cursor_idx = query.len();
                }

                // --- search navigation ---
                (KeyCode::Char('r'), true, _) | (KeyCode::Up, false, false) => {
                    if direction == SearchDirection::Backward {
                        index = index.saturating_add(1);
                    } else {
                        direction = SearchDirection::Backward;
                    }
                }
                (KeyCode::Char('s'), true, _) | (KeyCode::Down, false, false) => {
                    if direction == SearchDirection::Forward {
                        index = index.saturating_sub(1);
                    } else {
                        direction = SearchDirection::Forward;
                    }
                }

                // --- accept ---
                (KeyCode::Enter, ..) => {
                    crossterm::terminal::disable_raw_mode().expect("failed to disable raw mode");
                    execute!(out, cursor::MoveToColumn(0), Clear(ClearType::CurrentLine))
                        .expect("failed to clear line");
                    return if query.is_empty() || current_item == "<no match>" {
                        None
                    } else {
                        Some(format!("__execute__:{}", current_item))
                    };
                }
                (KeyCode::Tab, ..) => {
                    crossterm::terminal::disable_raw_mode().expect("failed to disable raw mode");
                    execute!(out, cursor::MoveToColumn(0), Clear(ClearType::CurrentLine))
                        .expect("failed to clear line");
                    return if query.is_empty() || current_item.is_empty() {
                        None
                    } else {
                        Some(current_item.to_string())
                    };
                }
                (KeyCode::Char('l'), true, _) => {
                    execute!(out, cursor::MoveTo(0, 0)).expect("failed to move cursor");
                    execute!(out, Clear(ClearType::FromCursorDown))
                        .expect("failed to clear screen");
                }

                // --- exit ---
                (KeyCode::Esc, ..)
                | (KeyCode::Down, ..)
                | (KeyCode::Char('c'), true, _)
                | (KeyCode::Char('g'), true, _) => {
                    crossterm::terminal::disable_raw_mode().expect("failed to disable raw mode");
                    execute!(out, cursor::MoveToColumn(0), Clear(ClearType::CurrentLine))
                        .expect("failed to clear line");
                    return None;
                }

                _ => {}
            }
        }
    }
}

fn delete_word_left(s: &mut String, cursor_pos: &mut usize) {
    let pos = *cursor_pos;
    if pos == 0 || pos > s.len() || !s.is_char_boundary(pos) {
        return;
    }

    let left_side = &s[..pos];
    let mut chars = left_side.char_indices().rev();

    if let Some((_, last_char)) = chars.next() {
        let looks_for_alphanumeric = last_char.is_alphanumeric();
        let mut boundary = 0;

        for (idx, ch) in chars {
            if ch.is_alphanumeric() != looks_for_alphanumeric {
                boundary = idx + ch.len_utf8();
                break;
            }
        }

        s.drain(boundary..pos);
        *cursor_pos = boundary;
    }
}

fn delete_left(s: &mut String, cursor_pos: &mut usize) {
    let pos = *cursor_pos;
    if pos <= s.len() && s.is_char_boundary(pos) {
        s.drain(0..pos);
        *cursor_pos = 0;
    }
}
