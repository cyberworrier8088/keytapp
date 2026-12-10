use std::io::{self, Write};

use crossterm::{
    cursor::MoveTo,
    queue,
    style::{Attribute, Color, Print, ResetColor, SetAttribute, SetForegroundColor},
    terminal::{self, Clear, ClearType},
};

use crate::stats;

pub fn render(stdout: &mut impl Write, target: &str, input: &str, elapsed: f64) -> io::Result<()> {
    let (columns, rows) = terminal::size()?;
    let width = usize::from(columns.saturating_sub(1)).max(1);
    let typed: Vec<char> = input.chars().collect();

    queue!(stdout, MoveTo(0, 0), Clear(ClearType::All))?;

    if columns < 40 || rows < 10 {
        queue!(stdout, Print("Enlarge terminal"))?;
        return stdout.flush();
    }

    queue!(stdout, Print("Keytab\r\n\r\n"))?;

    let mut column = 0;
    let mut index = 0;
    let mut row = 3;

    for word in target.split_inclusive(' ') {
        let word_len = word.chars().count();

        if column > 0 && column + word_len > width {
            queue!(stdout, Print("\r\n"))?;
            column = 0;
            row += 1;
        }

        if row >= rows.saturating_sub(3) {
            break;
        }

        for expected in word.chars() {
            match typed.get(index) {
                Some(&actual) => {
                    let color = if actual == expected {
                        Color::Green
                    } else {
                        Color::Red
                    };

                    queue!(stdout, SetForegroundColor(color), Print(actual))?;
                }

                None if index == typed.len() => {
                    queue!(
                        stdout,
                        SetForegroundColor(Color::White),
                        SetAttribute(Attribute::Underlined),
                        Print(expected),
                        SetAttribute(Attribute::NoUnderline)
                    )?;
                }

                None => {
                    queue!(stdout, SetForegroundColor(Color::DarkGrey), Print(expected))?;
                }
            }

            index += 1;
            column += 1;
        }
    }

    let result = stats::calculate(target, input, elapsed);

    let status = format!(
        "WPM: {:.1} | ACC: {:.1}% | Time: {:.1}s",
        result.wpm, result.accuracy, result.elapsed
    );

    queue!(
        stdout,
        ResetColor,
        MoveTo(0, rows.saturating_sub(2)),
        Print(status.chars().take(width).collect::<String>())
    )?;

    stdout.flush()
}
