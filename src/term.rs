use std::io::{Write, stdout};

use crossterm::event::KeyCode;
use crossterm::{
    event::{self, Event, KeyEvent, KeyModifiers},
    execute,
    terminal::{Clear, ClearType, enable_raw_mode},
};

pub fn run_search(items: Vec<String>) -> Option<String> {
    let mut query = String::new();
    let mut index = 0usize;

    let mut out = stdout();

    let (width, _) = crossterm::terminal::size().unwrap_or((80, 24));

    enable_raw_mode().ok()?;
    loop {
        let current_item = if query.is_empty() {
            ""
        } else {
            items
                .iter()
                .skip(index)
                .find(|cmd| cmd.contains(&query))
                .map(|s| s.as_str())
                .unwrap_or("<no match>")
        };

        let width = width as usize;
        let prefix = format!("(reverse-i-search)`{}`: ", query);
        let available_space = width.saturating_sub(prefix.len());

        let display_item = if current_item.len() > available_space {
            format!("{}...", &current_item[..available_space.saturating_sub(3)])
        } else {
            current_item.to_string()
        };

        execute!(out, Clear(ClearType::CurrentLine)).ok();
        print!("\r{}{}", prefix, display_item);
        out.flush().ok();
        // make ts multile so after C-s it says inront or back if u do things
        // also make exit func for the things that exit
        // also i think any textmovenet doenst exit only things that kill or apply exit

        if let Event::Key(KeyEvent {
            code, modifiers, ..
        }) = event::read().ok()?
        {
            let ctrl = modifiers.contains(KeyModifiers::CONTROL);
            let alt = modifiers.contains(KeyModifiers::ALT);

            match (code, ctrl, alt) {
                // --- query editing ---
                (KeyCode::Char(c), false, false) => {
                    query.push(c);
                    index = 0;
                }
                (KeyCode::Backspace, ..) => {
                    query.pop();
                    index = 0;
                }
                (KeyCode::Char('w'), true, _) => {
                    delete_word(&mut query);
                    index = 0;
                }
                (KeyCode::Char('u'), true, _) => { /* nuke left of cursor */ }

                // --- cursor movement ---
                (KeyCode::Left, false, false) | (KeyCode::Char('b'), true, false) => { /* left */ }
                (KeyCode::Right, false, false) | (KeyCode::Char('f'), true, false) => { /* right */
                }
                (KeyCode::Left, true, false) | (KeyCode::Char('b'), false, true) => { /* word left */
                }
                (KeyCode::Right, true, false) | (KeyCode::Char('f'), false, true) => { /* word right */
                }
                (KeyCode::Home, ..) | (KeyCode::Char('a'), true, _) => { /* line start */ }
                (KeyCode::End, ..) | (KeyCode::Char('e'), true, _) => { /* line end */ }

                // --- search navigation ---
                (KeyCode::Char('r'), true, _) => { /* prev match */ }
                (KeyCode::Char('s'), true, _) => { /* next match */ }
                (KeyCode::Up, ..) => {
                    index = index.saturating_add(1);
                }

                // --- accept ---
                (KeyCode::Enter, ..) => {
                    let _ = crossterm::terminal::disable_raw_mode();
                    println!();
                    return if query.is_empty() || current_item == "<no match>" {
                        None
                    } else {
                        Some(current_item.to_string())
                    };
                }
                (KeyCode::Tab, ..) => {
                    let _ = crossterm::terminal::disable_raw_mode();
                    println!();
                    return if query.is_empty() || current_item.is_empty() {
                        None
                    } else {
                        Some(current_item.to_string())
                    };
                }

                // --- exit ---
                (KeyCode::Esc, ..)
                | (KeyCode::Down, ..)
                | (KeyCode::Char('c'), true, _)
                | (KeyCode::Char('g'), true, _) => {
                    let _ = crossterm::terminal::disable_raw_mode();
                    println!();
                    return None;
                }

                _ => {}
            }
        }
    }
}

fn delete_word(s: &mut String) {
    let trimmed = s.trim_end();
    if trimmed.is_empty() {
        s.clear();
        return;
    }

    let mut chars = trimmed.char_indices().rev();

    if let Some((_, last_char)) = chars.next() {
        let looks_for_alphanumeric = last_char.is_alphanumeric();

        for (idx, ch) in chars {
            if ch.is_alphanumeric() != looks_for_alphanumeric {
                s.truncate(idx + ch.len_utf8());
                return;
            }
        }
    }

    s.clear();
}
