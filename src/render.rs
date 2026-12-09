use std::io::{self, Write};

use crossterm::{
    cursor::MoveToColumn,
    queue,
    style::{
        Attribute, Color, Print, ResetColor,
        SetAttribute, SetForegroundColor,
    },
    terminal::{Clear, ClearType},
};


pub fn render(
    stdout: &mut impl Write,
    target: &str,
    input: &str,
) -> io::Result<()> {
    let typed: Vec<char> = input.chars().collect();

    queue!(
        stdout,
        MoveToColumn(0),
        Clear(ClearType::CurrentLine)
    )?;

    for (i, expected) in target.chars().enumerate() {
        match typed.get(i) {
            Some(&actual) => {


                let color = if actual == expected {
                    Color::Green
                } else {
                    Color::Red
                };

                queue!(
                    stdout,
                    SetForegroundColor(color),
                    Print(actual)
                )?;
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
                queue!(
                    stdout,
                    SetForegroundColor(Color::DarkGrey),
                    Print(expected)
                )?;
            }
        }
    }

    queue!(stdout, ResetColor)?;
    stdout.flush()
}