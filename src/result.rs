use std::io::{self, Write};

use crossterm::{
    cursor::MoveTo,
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    queue,
    style::{Print, ResetColor, SetForegroundColor},
    terminal::{self, Clear, ClearType},
};

use crate::{input::RawMode, mode::Mode, stats::Stats, theme};

pub enum Action {
    Retry,
    Menu,
    Quit,
}

pub fn show(result: &Stats, mode: Mode) -> io::Result<Action> {
    let _raw = RawMode::enable()?;
    let mut stdout = io::stdout().lock();

    draw(&mut stdout, result, mode)?;

    loop {
        let key = match event::read()? {
            Event::Key(key) => key,

            Event::Resize(_, _) => {
                draw(&mut stdout, result, mode)?;
                continue;
            }

            _ => continue,
        };

        if key.kind != KeyEventKind::Press {
            continue;
        }

        match key.code {
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                return Ok(Action::Quit);
            }

            KeyCode::Char('r' | 'R') => {
                return Ok(Action::Retry);
            }

            KeyCode::Char('m' | 'M') => {
                return Ok(Action::Menu);
            }

            KeyCode::Char('q' | 'Q') | KeyCode::Esc => {
                return Ok(Action::Quit);
            }

            _ => {}
        }
    }
}

fn draw(stdout: &mut impl Write, result: &Stats, mode: Mode) -> io::Result<()> {
    let (columns, rows) = terminal::size()?;

    queue!(stdout, ResetColor, MoveTo(0, 0), Clear(ClearType::All))?;

    if columns < 40 || rows < 12 {
        queue!(stdout, Print("Enlarge terminal"))?;
        return stdout.flush();
    }

    let label = match mode {
        Mode::Time(seconds) => format!("{seconds} seconds"),
        Mode::Words(count) => format!("{count} words"),
    };

    queue!(
        stdout,
        Print("Keytap\r\n"),
        Print(format!("Result | {label}\r\n\r\n")),
        SetForegroundColor(theme::ACCENT),
        Print(format!("WPM: {:.1}\r\n", result.wpm)),
        Print(format!("Accuracy: {:.1}%\r\n", result.accuracy)),
        SetForegroundColor(theme::SUCCESS),
        Print(format!("Correct: {}\r\n", result.correct)),
        SetForegroundColor(theme::ERROR),
        Print(format!("Incorrect: {}\r\n", result.incorrect)),
        ResetColor,
        Print(format!("Time: {:.2}s\r\n\r\n", result.elapsed)),
        SetForegroundColor(theme::MUTED),
        Print("[R] Retry  [M] Menu  [Q] Quit"),
        ResetColor
    )?;

    stdout.flush()
}
