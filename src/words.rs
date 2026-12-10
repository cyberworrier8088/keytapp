// This for genrte new texts :)

use rand::prelude::IndexedRandom;

const WORDS: &[&str] = &[
    "the", "time", "work", "good", "make", "take", "know", "think", "look", "come", "want", "give",
    "find", "tell", "need", "help", "keep", "read", "play", "move", "life", "world", "place",
    "small", "great", "right", "house", "point", "water", "light", "sound", "write", "learn",
    "start", "night", "never", "under", "after", "again", "every", "rust", "code", "fast", "type",
    "open", "line", "word", "text", "test", "speed", "about", "above", "across", "action", "along",
    "always", "answer", "around", "away", "back", "base", "begin", "below", "best", "better",
    "black", "blue", "book", "both", "bring", "build", "call", "carry", "change", "check", "clear",
    "close", "cloud", "color", "common", "could", "count", "cover", "daily", "dark", "data",
    "deep", "done", "door", "down", "draw", "dream", "drive", "early", "earth", "easy", "edge",
    "enough", "even", "face", "fact", "fall", "feel", "field", "fire", "first", "floor", "follow",
    "food", "form", "free", "fresh", "friend", "front", "full", "game", "girl", "glass", "green",
    "group", "grow", "half", "hand", "hard", "head", "heart", "high", "hold", "home", "hope",
    "hour", "idea", "inside", "just", "kind", "land", "large", "last", "late", "leave", "left",
    "level", "list", "little", "live", "local", "long", "love", "main", "mean", "mind", "more",
    "most", "music", "name", "near", "next", "note", "number", "often", "once", "only", "order",
    "other", "page", "paper", "part", "past", "path", "people", "plan", "power", "press", "quick",
    "quiet", "rain", "reach", "real", "rest", "road", "room", "round", "run", "same", "save",
    "school", "screen", "second", "send", "short", "show", "side", "simple", "slow", "space",
    "stand", "state", "still", "stone", "story",
];

pub fn generate(count: usize) -> String {
    let mut rng = rand::rng();

    (0..count)
        .filter_map(|_| WORDS.choose(&mut rng).copied())
        .collect::<Vec<_>>()
        .join(" ")
}
