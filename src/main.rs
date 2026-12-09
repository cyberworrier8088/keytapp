use std::io;
use std::time::Instant;

fn main() {
    let target = "rust is fast and reliable";

    println!("Keytap\n");
    println!("Type the following text:\n");
    println!("{target}\n");

    let mut input = String::new();

    let start = Instant::now();

    // input
    io::stdin()
        .read_line(&mut input)
        .expect("failed to read input :(");

    let elapsed = start.elapsed().as_secs_f64();

    let input = input.trim_end_matches(['\r', '\n']);

    let typed = input.chars().count();

    let correct = input
        .chars()
        .zip(target.chars())
        .filter(|(a, b)| a == b)
        .count();

    let incorrect = typed - correct;

    let accuracy = if typed > 0 {
        correct as f64 / typed as f64 * 100.0
    } else {
        0.0
    };

    let wpm = if elapsed > 0.0 {
        (correct as f64 / 5.0) / (elapsed / 60.0)
    } else {
        0.0
    };

    println!("\n Result");
    println!("Time: {:.2}s", elapsed);
    println!("WPM: {:.1}", wpm);
    println!("Accuracy: {:.1}%", accuracy);
    println!("Correct: {correct}");
    println!("Incorrect: {incorrect}");
}
