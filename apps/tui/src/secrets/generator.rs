use rand::seq::IndexedRandom;

const LETTERS: &[u8] = b"abcdefghijkmnopqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ";
const DIGITS: &[u8] = b"23456789";
const SYMBOLS: &[u8] = b"!#$%&*+-=?@^_~";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GeneratorOptions {
    pub length: usize,
    pub symbols: bool,
}

impl Default for GeneratorOptions {
    fn default() -> Self {
        Self { length: 24, symbols: true }
    }
}

pub fn generate_password(options: GeneratorOptions) -> String {
    let mut alphabet: Vec<u8> = [LETTERS, DIGITS].concat();
    if options.symbols {
        alphabet.extend_from_slice(SYMBOLS);
    }
    let mut rng = rand::rng();
    (0..options.length.max(1))
        .map(|_| char::from(*alphabet.choose(&mut rng).unwrap_or(&b'x')))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn respects_length_and_symbol_choice() {
        let plain = generate_password(GeneratorOptions { length: 40, symbols: false });
        assert_eq!(plain.chars().count(), 40);
        assert!(plain.chars().all(char::is_alphanumeric));
        assert_ne!(plain, generate_password(GeneratorOptions { length: 40, symbols: false }));
    }
}
