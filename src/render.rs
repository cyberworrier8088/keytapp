use std::io::{self, Write};

use crossterm::{
    cursor::MoveTo,
    queue,
    style::{Attribute, Print, ResetColor, SetAttribute, SetForegroundColor},
    terminal::{self, Clear, ClearType},
};

use crate::{mode::Mode, stats, theme};

pub fn render(
    stdout: &mut impl Write,
    target: &str,
    input: &str,
    elapsed: f64,
    mode: Mode,
    attempts: usize,
    mistakes: usize,
) -> io::Result<()> {
    let (columns, rows) = terminal::size()?;
    let width = usize::from(columns.saturating_sub(1));

    queue!(stdout, ResetColor, MoveTo(0, 0))?;

    if columns < 40 || rows < 10 {
        queue!(stdout, Clear(ClearType::All), Print("Enlarge terminal"))?;
        return stdout.flush();
    }

    let typed: Vec<char> = input.chars().collect();
    let lines = wrap(target, width);

    let mut current_line: usize = 0;

    for (i, (start, line)) in lines.iter().enumerate() {
        if typed.len() >= *start {
            current_line = i;
        }

        if typed.len() < *start + line.chars().count() {
            break;
        }
    }

    let visible_rows = usize::from(rows - 6);
    let first_line = current_line
        .saturating_sub(visible_rows / 2)
        .min(lines.len().saturating_sub(visible_rows));

    let label = match mode {
        Mode::Words(count) => format!("words {count}"),
        Mode::Time(seconds) => format!("time {seconds}s"),
    };

    queue!(
        stdout,
        MoveTo(0, 0),
        Print(format!("Keytap | {label}")),
        MoveTo(0, 1),
        Print("Esc or Ctrl+C to cancel")
    )?;

    for (row, (start, line)) in lines.iter().skip(first_line).take(visible_rows).enumerate() {
        queue!(stdout, MoveTo(0, row as u16 + 3))?;

        for (offset, expected) in line.chars().enumerate() {
            let index = *start + offset;

            match typed.get(index) {
                Some(&actual) => {
                    let color = if actual == expected {
                        theme::TEXT
                    } else {
                        theme::ERROR
                    };

                    queue!(stdout, SetForegroundColor(color), Print(actual))?;
                }

                None if index == typed.len() => {
                    queue!(
                        stdout,
                        SetForegroundColor(theme::ACCENT),
                        SetAttribute(Attribute::Underlined),
                        Print(expected),
                        SetAttribute(Attribute::NoUnderline)
                    )?;
                }

                None => {
                    queue!(stdout, SetForegroundColor(theme::MUTED), Print(expected))?;
                }
            }
        }

        queue!(stdout, ResetColor, Clear(ClearType::UntilNewLine))?;
    }

    let drawn_rows = lines.len().saturating_sub(first_line).min(visible_rows);

    for row in drawn_rows..visible_rows {
        queue!(
            stdout,
            MoveTo(0, row as u16 + 3),
            Clear(ClearType::CurrentLine)
        )?;
    }

    let result = stats::calculate(target, input, elapsed, attempts, mistakes);

    let time = match mode {
        Mode::Time(seconds) => (seconds as f64 - elapsed).max(0.0),

        Mode::Words(_) => elapsed,
    };

    let status = format!(
        "WPM: {:.1} | ACC: {:.1}% | {:.1}s",
        result.wpm, result.accuracy, time
    );

    queue!(
        stdout,
        ResetColor,
        MoveTo(0, rows - 2),
        Print(status.chars().take(width).collect::<String>()),
        Clear(ClearType::UntilNewLine)
    )?;

    stdout.flush()
}

fn wrap(target: &str, width: usize) -> Vec<(usize, String)> {
    let mut lines = Vec::new();
    let mut line = String::new();
    let mut start = 0;
    let mut index = 0;

    for word in target.split_inclusive(' ') {
        if !line.is_empty() && line.len() + word.len() > width {
            lines.push((start, std::mem::take(&mut line)));
            start = index;
        }

        line.push_str(word);
        index += word.len();
    }

    if !line.is_empty() {
        lines.push((start, line));
    }

    lines
}
