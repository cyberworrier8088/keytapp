mod input;
mod menu;
mod mode;
mod render;
mod stats;
mod words;

use std::io;

fn main() -> io::Result<()> {
    let Some(mode) = menu::select()? else {
        return Ok(());
    };

    let mut target = words::generate(mode.word_count());

    let Some((typed, elapsed)) = input::read_input(&mut target, mode)? else {
        println!("\n\nTest cancelled.");
        return Ok(());
    };

    let result = stats::calculate(&target, &typed, elapsed);

    println!("Keytap\n");
    println!("Result");
    println!("Time: {:.2}s", result.elapsed);
    println!("WPM: {:.1}", result.wpm);
    println!("Accuracy: {:.1}%", result.accuracy);
    println!("Correct: {}", result.correct);
    println!("Incorrect: {}", result.incorrect);

    Ok(())
}
