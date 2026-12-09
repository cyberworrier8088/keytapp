use std::io::{self, Write};

use crossterm::{
    cursor::{MoveToColumn, MoveToPreviousLine},
    queue,
    style::{Attribute, Color, Print, ResetColor, SetAttribute, SetForegroundColor},
    terminal::{Clear, ClearType},
};

use crate::stats;

pub fn render(stdout: &mut impl Write, target: &str, input: &str, elapsed: f64) -> io::Result<()> {
    let typed: Vec<char> = input.chars().collect();

    queue!(stdout, MoveToColumn(0), Clear(ClearType::CurrentLine))?;

    for (i, expected) in target.chars().enumerate() {
        match typed.get(i) {
            Some(&actual) => {
                let color = if actual == expected {
                    Color::Green
                } else {
                    Color::Red
                };

                queue!(stdout, SetForegroundColor(color), Print(actual))?;
            }

            None if i == typed.len() => {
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
    }

    // result live
    let result = stats::calculate(target, input, elapsed);

    queue!(
        stdout,
        ResetColor,
        Print("\r\n"),
        Clear(ClearType::CurrentLine),
        Print(format!(
            "WPM: {:.1} | ACC: {:.1}% | Time: {:.1}s",
            result.wpm, result.accuracy, result.elapsed
        )),
        MoveToPreviousLine(1),
        MoveToColumn(0)
    )?;

    stdout.flush()
}
