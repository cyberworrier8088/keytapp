use std::io;
use std::time::{Duration, Instant};

use crossterm::{
    cursor::{Hide, Show},
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};

use crate::{mode::Mode, render, words};

pub(crate) struct RawMode;

impl RawMode {
    pub(crate) fn enable() -> io::Result<Self> {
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

pub fn read_input(target: &mut String, mode: Mode) -> io::Result<Option<(String, f64)>> {
    let _raw = RawMode::enable()?;
    let mut stdout = io::stdout();

    let mut input = String::new();
    let mut start: Option<Instant> = None;
    let limit = mode.duration();

    loop {
        let elapsed = start.map(|time| time.elapsed()).unwrap_or_default();

        if let Some(limit) = limit {
            if elapsed >= limit {
                return Ok(Some((input, limit.as_secs_f64())));
            }

            if target.chars().count().saturating_sub(input.chars().count()) < 50 {
                target.push(' ');
                target.push_str(&words::generate(25));
            }
        } else if input.chars().count() >= target.chars().count() {
            return Ok(Some((input, elapsed.as_secs_f64())));
        }

        render::render(&mut stdout, target, &input, elapsed.as_secs_f64(), mode)?;

        let timeout = limit
            .filter(|_| start.is_some())
            .map(|limit| limit.saturating_sub(elapsed))
            .unwrap_or(Duration::from_millis(100))
            .min(Duration::from_millis(100));

        if !event::poll(timeout)? {
            continue;
        }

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

            KeyCode::Char(c) if c.is_ascii_graphic() || c == ' ' => {
                if key
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
                {
                    continue;
                }

                if let (Some(start), Some(limit)) = (start, limit) {
                    if start.elapsed() >= limit {
                        return Ok(Some((input, limit.as_secs_f64())));
                    }
                }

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
