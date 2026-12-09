// This for genrte new texts :)

use rand::prelude::IndexedRandom;

const WORDS: &[&str] = &[
    "the", "time", "work", "good", "make", "take", "know", "think", "look", "come", "want", "give",
    "find", "tell", "need", "help", "keep", "read", "play", "move", "life", "world", "place",
    "small", "great", "right", "house", "point", "water", "light", "sound", "write", "learn",
    "start", "night", "never", "under", "after", "again", "every", "rust", "code", "fast", "type",
    "open", "line", "word", "text", "test", "speed",
];

pub fn generate(count: usize) -> String {
    let mut rng = rand::rng();

    (0..count)
        .filter_map(|_| WORDS.choose(&mut rng).copied())
        .collect::<Vec<_>>()
        .join(" ")
}
