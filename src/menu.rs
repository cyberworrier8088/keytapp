use std::io::{self, Write};

use crossterm::{
    cursor::MoveTo,
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    queue,
    style::{Color, Print, ResetColor, SetForegroundColor},
    terminal::{self, Clear, ClearType},
};

use crate::{input::RawMode, mode::Mode};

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
                draw(&mut stdout, selected)?;
                continue;
            }

            _ => continue,
        };

        if key.kind == KeyEventKind::Release {
            continue;
        }

        match key.code {
            KeyCode::Up => {
                selected = if selected == 0 {
                    MODES.len() - 1
                } else {
                    selected - 1
                };
            }

            KeyCode::Down => {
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

    if columns < 40 || rows < 13 {
        queue!(
            stdout,
            Print("Enlarge terminal"),
            Clear(ClearType::FromCursorDown)
        )?;
        return stdout.flush();
    }

    queue!(
        stdout,
        Print("Keytap\r\n\r\n"),
        Print("Select a test mode\r\n\r\n")
    )?;

    for (index, mode) in MODES.iter().enumerate() {
        let label = match mode {
            Mode::Time(seconds) => format!("{seconds} seconds"),
            Mode::Words(count) => format!("{count} words"),
        };

        if index == selected {
            queue!(
                stdout,
                SetForegroundColor(Color::Yellow),
                Print(format!("> {label}\r\n"))
            )?;
        } else {
            queue!(
                stdout,
                SetForegroundColor(Color::DarkGrey),
                Print(format!("   {label}\r\n"))
            )?;
        }
    }

    queue!(
        stdout,
        ResetColor,
        Print("\r\nUp/Down: Move | Enter: Select | Esc: Quit"),
        Clear(ClearType::FromCursorDown)
    )?;

    stdout.flush()
}
