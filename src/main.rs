mod input;
mod menu;
mod mode;
mod render;
mod result;
mod stats;
mod theme;
mod words;

use std::io;

fn main() -> io::Result<()> {
    loop {
        let Some(mode) = menu::select()? else {
            return Ok(());
        };

        loop {
            let mut target = words::generate(mode.word_count());

            let Some((typed, elapsed, attempts, mistakes)) = input::read_input(&mut target, mode)?
            else {
                break;
            };

            let stats = stats::calculate(&target, &typed, elapsed, attempts, mistakes);

            match result::show(&stats, mode)? {
                result::Action::Retry => continue,
                result::Action::Menu => break,
                result::Action::Quit => return Ok(()),
            }
        }
    }
}
