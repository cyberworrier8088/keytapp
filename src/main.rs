use std::io;

fn main() {
    let target = "rust is fast and reliable";

    println!("Keytap\n");
    println!("Type the following text:\n");
    println!("{target}\n");

    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("failed to read input :(");

    let input = input.trim_end_matches(['\r', '\n']);

    if input == target {
        println!("Correct!");
    } else {
        println!("Incorrect!!!!!");
    }
}
