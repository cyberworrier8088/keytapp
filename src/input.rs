use std::io;
use std::time::{Duration, Instant};

use crossterm::{
    cursor::{Hide, Show},
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};

use crate::render;

struct RawMode;

impl RawMode {
    fn enable() -> io::Result<Self> {
        terminal::enable_raw_mode()?;

        if let Err(error) = execute!(io::stdout(), EnterAlternateScreen, Hide) {
            let _ = execute!(io::stdout(), Show, LeaveAlternateScreen);

            let _ = terminal::disable_raw_mode();
            return Err(error);
        }

        Ok(Self)
    }
}

impl Drop for RawMode {
    fn drop(&mut self) {
        let _ = execute!(io::stdout(), Show, LeaveAlternateScreen);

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
        let elapsed = start
            .map(|time| time.elapsed().as_secs_f64())
            .unwrap_or(0.0);

        render::render(&mut stdout, target, &input, elapsed)?;

        if input.chars().count() >= target_len {
            return Ok(Some((input, elapsed)));
        }

        if !event::poll(Duration::from_millis(100))? {
            continue;
        };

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

            _ => {}
        }
    }
}
