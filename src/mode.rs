use std::time::Duration;

#[derive(Clone, Copy)]
pub enum Mode {
    Words(usize),
    Time(u64),
}

impl Mode {
    pub fn duration(self) -> Option<Duration> {
        match self {
            Self::Words(_) => None,
            Self::Time(seconds) => Some(Duration::from_secs(seconds)),
        }
    }

    pub fn word_count(self) -> usize {
        match self {
            Self::Words(count) => count,
            Self::Time(_) => 100,
        }
    }
}
