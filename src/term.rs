use std::io::{Write, stdout};

use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{Clear, ClearType, disable_raw_mode, enable_raw_mode},
};

pub fn run_search(items: Vec<String>) -> Option<String> {
    let mut query = String::new();
    let mut index = 0usize;

    let mut out = stdout();

    enable_raw_mode().ok()?;
    loop {
        let current_item = items
            .iter()
            .skip(index)
            .find(|cmd| cmd.contains(&query))
            .map(|s| s.as_str())
            .unwrap_or("<no match>");

        execute!(out, Clear(ClearType::CurrentLine)).ok();
        print!("\r(reverse-i-search)`{}`: {}", query, current_item);
        out.flush().ok();

        if let Event::Key(key) = event::read().ok()? {
            match key.code {
                KeyCode::Char(c) => {
                    query.push(c);
                    index = 0;
                }
                KeyCode::Backspace => {
                    query.pop();
                    index = 0;
                }
                KeyCode::Up => {
                    index = index.saturating_add(1);
                }
                KeyCode::Down => {
                    index = index.saturating_sub(1);
                }
                KeyCode::Enter => {
                    let _ = disable_raw_mode();
                    println!();
                    return if current_item == "<no match>" {
                        None
                    } else {
                        Some(current_item.to_string())
                    };
                }
                KeyCode::Esc => {
                    let _ = disable_raw_mode();
                    println!();
                    return None;
                }
                _ => {}
            }
        }
    }
}
