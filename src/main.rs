mod input;
mod stats;

use std::io;

fn main() -> io::Result<()> {
    let target = "rust is fast and reliable";

    println!("Keytap\n");
    println!("Type the following text:\n");
    println!("{target}\n");
    println!("Esc or Ctrl+C to cancel\n");

    let Some((typed, elapsed)) = input::read_input(target)? else {
        println!("\nTest cancelled.");
        return Ok(());
    };

    let result = stats::calculate(target, &typed, elapsed);

    println!("\nResult");
    println!("Time: {:.2}s", result.elapsed);
    println!("WPM: {:.1}", result.wpm);
    println!("Accuracy: {:.1}%", result.accuracy);
    println!("Correct: {}", result.correct);
    println!("Incorrect: {}", result.incorrect);

    Ok(())
}
