use std::io::{Write, stdout};

use crossterm::{
    event::{self, Event, KeyEvent, KeyModifiers},
    execute,
    terminal::{Clear, ClearType, disable_raw_mode, enable_raw_mode},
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

        if let Event::Key(key) = event::read().ok()? {
            match key {
                KeyEvent {
                    code: event::KeyCode::Char('w'),
                    modifiers: KeyModifiers::CONTROL,
                    ..
                } => {
                    query.clear();
                    index = 0;
                }

                KeyEvent {
                    code: event::KeyCode::Char(c),
                    modifiers: KeyModifiers::NONE,
                    ..
                }
                | KeyEvent {
                    code: event::KeyCode::Char(c),
                    modifiers: KeyModifiers::SHIFT,
                    ..
                } => {
                    query.push(c);
                    index = 0;
                }

                KeyEvent {
                    code: event::KeyCode::Backspace,
                    ..
                } => {
                    query.pop();
                    index = 0;
                }

                KeyEvent {
                    code: event::KeyCode::Up,
                    ..
                } => {
                    index = index.saturating_add(1);
                }

                KeyEvent {
                    code: event::KeyCode::Down,
                    ..
                } => {
                    index = index.saturating_sub(1);
                }

                KeyEvent {
                    code: event::KeyCode::Enter,
                    ..
                } => {
                    let _ = disable_raw_mode();
                    println!();
                    return if query.is_empty() || current_item == "<no match>" {
                        None
                    } else {
                        Some(current_item.to_string())
                    };
                }

                KeyEvent {
                    code: event::KeyCode::Esc,
                    ..
                } => {
                    let _ = disable_raw_mode();
                    println!();
                    return None;
                }

                _ => {}
            }
        }
    }
}
