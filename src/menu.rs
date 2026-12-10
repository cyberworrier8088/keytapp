use std::io::{self, Write};

use crossterm::{
    cursor::MoveTo,
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    queue,
    style::{Print, ResetColor, SetForegroundColor},
    terminal::{self, Clear, ClearType},
};

use crate::{input::RawMode, mode::Mode, theme};

const MODES: &[Mode] = &[
    Mode::Time(15),
    Mode::Time(30),
    Mode::Time(60),
    Mode::Time(120),
    Mode::Words(25),
    Mode::Words(50),
    Mode::Words(100),
];

pub fn select() -> io::Result<Option<Mode>> {
    let _raw = RawMode::enable()?;
    let mut stdout = io::stdout();
    let mut selected = 1;

    draw(&mut stdout, selected)?;

    loop {
        let key = match event::read()? {
            Event::Key(key) => key,
            Event::Resize(_, _) => {
                queue!(stdout, Clear(ClearType::All))?;
                draw(&mut stdout, selected)?;
                continue;
            }

            _ => continue,
        };

        if key.kind == KeyEventKind::Release {
            continue;
        }

        match key.code {
            KeyCode::Up | KeyCode::Char('k') => {
                selected = if selected == 0 {
                    MODES.len() - 1
                } else {
                    selected - 1
                };
            }

            KeyCode::Down | KeyCode::Char('j') => {
                selected = (selected + 1) % MODES.len();
            }

            KeyCode::Enter => {
                return Ok(Some(MODES[selected]));
            }

            KeyCode::Esc => return Ok(None),

            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                return Ok(None);
            }

            _ => continue,
        }

        draw(&mut stdout, selected)?;
    }
}

fn draw(stdout: &mut impl Write, selected: usize) -> io::Result<()> {
    let (columns, rows) = terminal::size()?;

    queue!(stdout, ResetColor, MoveTo(0, 0))?;

    if columns < 40 || rows < 19 {
        queue!(
            stdout,
            Print("Enlarge terminal"),
            Clear(ClearType::FromCursorDown)
        )?;
        return stdout.flush();
    }

    let x = (columns - 38) / 2;
    let y = (rows - 19) / 2;

    queue!(
        stdout,
        MoveTo(x, y),
        SetForegroundColor(theme::ACCENT),
        Print("Keytap"),
        MoveTo(x, y + 1),
        SetForegroundColor(theme::MUTED),
        Print("A terminal typing test."),
        MoveTo(x, y + 4),
        Print("TIME")
    )?;

    for (index, mode) in MODES.iter().enumerate() {
        let row = if index < 4 {
            y + 5 + index as u16
        } else {
            y + 7 + index as u16
        };

        if index == 4 {
            queue!(
                stdout,
                MoveTo(x, y + 10),
                SetForegroundColor(theme::MUTED),
                Print("WORDS")
            )?;
        }

        let label = match mode {
            Mode::Time(seconds) => format!("{seconds} seconds"),
            Mode::Words(count) => format!("{count} words"),
        };

        let (prefix, color) = if index == selected {
            ("> ", theme::ACCENT)
        } else {
            ("  ", theme::TEXT)
        };

        queue!(
            stdout,
            MoveTo(x, row),
            SetForegroundColor(color),
            Print(format!("{prefix}{label:<20}"))
        )?;
    }

    queue!(
        stdout,
        MoveTo(x, y + 16),
        SetForegroundColor(theme::MUTED),
        Print("Up/Down: Move | Enter: Select"),
        MoveTo(x, y + 17),
        Print("Esc: quit"),
        ResetColor,
        Clear(ClearType::FromCursorDown)
    )?;

    stdout.flush()
}
