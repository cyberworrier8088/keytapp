mod input;
mod render;
mod stats;
mod words;

use std::io;

fn main() -> io::Result<()> {
    let target = words::generate(25);

    let Some((typed, elapsed)) = input::read_input(&target)? else {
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
