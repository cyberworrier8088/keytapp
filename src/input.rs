use std::io;
use std::time::{Duration, Instant};

use crossterm::{
    cursor::{Hide, Show},
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute, queue,
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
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

pub fn read_input(
    target: &mut String,
    mode: Mode,
) -> io::Result<Option<(String, f64, usize, usize)>> {
    let _raw = RawMode::enable()?;
    let mut stdout = io::stdout().lock();

    let mut input = String::new();
    let mut attempts = 0;
    let mut mistakes = 0;
    let mut start: Option<Instant> = None;
    let limit = mode.duration();
    let mut dirty = true;
    let mut last_tick = 0;

    loop {
        let elapsed = start.map(|time| time.elapsed()).unwrap_or_default();

        if let Some(limit) = limit {
            if elapsed >= limit {
                return Ok(Some((input, limit.as_secs_f64(), attempts, mistakes)));
            }

            if target.chars().count().saturating_sub(input.chars().count()) < 50 {
                target.push(' ');
                target.push_str(&words::generate(25));
            }
        } else if input.chars().count() >= target.chars().count() {
            return Ok(Some((input, elapsed.as_secs_f64(), attempts, mistakes)));
        }

        let tick = elapsed.as_millis() / 100;

        if dirty || tick != last_tick {
            render::render(
                &mut stdout,
                target,
                &input,
                elapsed.as_secs_f64(),
                mode,
                attempts,
                mistakes,
            )?;

            dirty = false;
            last_tick = tick;
        }

        let timeout = limit
            .filter(|_| start.is_some())
            .map(|limit| limit.saturating_sub(elapsed))
            .unwrap_or(Duration::from_millis(100))
            .min(Duration::from_millis(100));

        if !event::poll(timeout)? {
            continue;
        }

        let key = match event::read()? {
            Event::Key(key) => key,
            Event::Resize(_, _) => {
                queue!(stdout, Clear(ClearType::All))?;
                dirty = true;
                continue;
            }

            _ => continue,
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

                if let (Some(start), Some(limit)) = (start, limit)
                    && start.elapsed() >= limit
                {
                    return Ok(Some((input, limit.as_secs_f64(), attempts, mistakes)));
                }

                start.get_or_insert_with(Instant::now);

                attempts += 1;

                if target.as_bytes().get(input.len()) != Some(&(c as u8)) {
                    mistakes += 1;
                }
                input.push(c);

                dirty = true;
            }

            KeyCode::Backspace => {
                if let (Some(start), Some(limit)) = (start, limit)
                    && start.elapsed() >= limit
                {
                    return Ok(Some((input, limit.as_secs_f64(), attempts, mistakes)));
                }

                if input.pop().is_some() {
                    dirty = true;
                }
            }

            _ => {}
        }
    }
}
