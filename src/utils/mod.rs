//! Reusable Advent of Code helpers.

use std::{fs, path::PathBuf};

/// Reads the input for `day` from the repository's `input` directory.
///
/// Existing inputs may be named either `1.txt` or `01.txt`.  New inputs
/// should use the zero-padded form for consistent sorting.
pub fn read_input(day: u8) -> String {
    assert!((1..=25).contains(&day), "day must be between 1 and 25");

    let padded = PathBuf::from(format!("input/{day:02}.txt"));
    let legacy = PathBuf::from(format!("input/{day}.txt"));
    let path = if padded.exists() { padded } else { legacy };

    fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("could not read {}: {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::read_input;

    #[test]
    fn rejects_an_invalid_day() {
        assert!(std::panic::catch_unwind(|| read_input(0)).is_err());
        assert!(std::panic::catch_unwind(|| read_input(26)).is_err());
    }
}
