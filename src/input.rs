use std::io::{self, Write};
use std::time::Instant;

use crossterm::{
    cursor::MoveToColumn,
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{self, Clear, ClearType},
};

struct RawMode;

impl RawMode {
    fn enable() -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        Ok(Self)
    }
}

impl Drop for RawMode {
    fn drop(&mut self) {
        let _ = terminal::disable_raw_mode();
    }
}

pub fn read_input(target: &str) -> io::Result<Option<(String, f64)>> {
    let _raw = RawMode::enable()?;
    let mut stdout = io::stdout();

    let mut input = String::new();
    let mut start: Option<Instant> = None;
    let target_len = target.chars().count();

    loop {
        let Event::Key(key) = event::read()? else {
            continue;
        };

        if key.kind == KeyEventKind::Release {
            continue;
        }

        match key.code {
            KeyCode::Esc => return Ok(None),

            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                return Ok(None);
            }

            KeyCode::Char(c)
                if !key
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
            {
                start.get_or_insert_with(Instant::now);
                input.push(c);
            }

            KeyCode::Backspace => {
                input.pop();
            }

            _ => continue,
        }

        execute!(stdout, MoveToColumn(0), Clear(ClearType::CurrentLine))?;

        write!(stdout, "{input}")?;
        stdout.flush()?;

        if input.chars().count() >= target_len {
            let elapsed = start
                .map(|time| time.elapsed().as_secs_f64())
                .unwrap_or(0.0);

            return Ok(Some((input, elapsed)));
        }
    }
}
