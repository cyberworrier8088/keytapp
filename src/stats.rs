pub struct Stats {
    pub elapsed: f64,
    pub correct: usize,
    pub incorrect: usize,
    pub accuracy: f64,
    pub wpm: f64,
}
// calculate
pub fn calculate(
    target: &str,
    input: &str,
    elapsed: f64,
    attempts: usize,
    mistakes: usize,
) -> Stats {
    let typed = input.chars().count();

    let correct = input
        .chars()
        .zip(target.chars())
        .filter(|(a, b)| a == b)
        .count();
    let incorrect = typed - correct;

    let accuracy = if attempts > 0 {
        (attempts - mistakes) as f64 / attempts as f64 * 100.0
    } else {
        0.0
    };

    let wpm = if elapsed > 0.0 {
        (correct as f64 / 5.0) / (elapsed / 60.0)
    } else {
        0.0
    };

    Stats {
        elapsed,
        correct,
        incorrect,
        accuracy,
        wpm,
    }
}
