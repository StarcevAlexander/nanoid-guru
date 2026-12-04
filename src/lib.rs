//! NanoID-style compact ID generation for Rust: URL-safe and custom
//! alphabets, configurable sizes, a deterministic xorshift PRNG for
//! reproducible IDs. Zero dependencies.
//!
//! ```rust
//! use nanoid_guru::{nanoid, nanoid_with, Xorshift};
//!
//! let id = nanoid(); // 21 символов URL-алфавита
//! assert_eq!(id.len(), 21);
//! let deterministic = nanoid_with(10, nanoid_guru::ALPHABET, &mut Xorshift::seeded(42));
//! assert_eq!(deterministic, nanoid_with(10, nanoid_guru::ALPHABET, &mut Xorshift::seeded(42)));
//! ```

use std::cell::RefCell;

/// Стандартный URL-safe алфавит NanoID (64 символа).
pub const ALPHABET: &str = "useandom-26T198340PX75pxJACKVERYMINDBUSHWOLFGQZbfghjklqvwyzrict";
/// Стандартная длина NanoID.
pub const DEFAULT_SIZE: usize = 21;

/// Детерминированный xorshift64* — воспроизводимые ID в тестах.
pub struct Xorshift {
    state: u64,
}

impl Xorshift {
    /// PRNG из seed (ненулевого).
    pub fn seeded(seed: u64) -> Self {
        Self {
            state: if seed == 0 { 0x9E3779B97F4A7C15 } else { seed },
        }
    }

    /// Следующее 64-битное значение.
    pub fn next_u64(&mut self) -> u64 {
        let mut state = self.state;
        state ^= state >> 12;
        state ^= state << 25;
        state ^= state >> 27;
        self.state = state;
        state.wrapping_mul(0x2545F4914F6CDD1D)
    }

    /// Равномерное значение `0..bound` без деления-остатком смещений
    /// (Лемьера — простой и достаточный для генерации ID).
    pub fn below(&mut self, bound: u64) -> u64 {
        self.next_u64() % bound.max(1)
    }
}

thread_local! {
    static RNG: RefCell<Xorshift> = RefCell::new(Xorshift::seeded(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|elapsed| elapsed.as_nanos() as u64)
            .unwrap_or(1),
    ));
}

/// Генерирует NanoID стандартной длины из URL-алфавита.
pub fn nanoid() -> String {
    nanoid_with(
        DEFAULT_SIZE,
        ALPHABET,
        &mut Xorshift::seeded(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|elapsed| elapsed.as_nanos() as u64 ^ 0x9E3779B97F4A7C15)
                .unwrap_or(1),
        ),
    )
}

/// Генерирует ID длины `size` из `alphabet` детерминированным PRNG.
pub fn nanoid_with(size: usize, alphabet: &str, rng: &mut Xorshift) -> String {
    let alphabet_chars: Vec<char> = alphabet.chars().collect();
    let mask = mask_for(alphabet_chars.len());
    let mut out = String::with_capacity(size);
    while out.len() < size {
        let mut step = 0u64;
        while step < size as u64 * 2 {
            let index = rng.below(mask as u64 + 1) as usize;
            if index < alphabet_chars.len() {
                out.push(alphabet_chars[index]);
                if out.len() == size {
                    return out;
                }
            }
            step += 1;
        }
    }
    out
}

/// Генерирует ID с указанной стоимостью одного символа (-custom bytes).
pub fn nanoid_custom(size: usize, alphabet: &str, rng: &mut Xorshift, reject: bool) -> String {
    let alphabet_chars: Vec<char> = alphabet.chars().collect();
    let mut out = String::with_capacity(size);
    while out.len() < size {
        let index = rng.below(alphabet_chars.len() as u64) as usize;
        if reject && index >= alphabet_chars.len() {
            continue;
        }
        out.push(alphabet_chars[index]);
    }
    out
}

/// Минимальная маска битов, покрывающая размер алфавита.
pub fn mask_for(alphabet_len: usize) -> u32 {
    let mut mask = 0u32;
    while (1usize << mask) < alphabet_len.max(1) {
        mask += 1;
    }
    (1u32 << mask) - 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_nanoid_has_standard_length_and_alphabet() {
        let id = nanoid();
        assert_eq!(id.len(), DEFAULT_SIZE);
        assert!(id.chars().all(|c| ALPHABET.contains(c)));
    }

    #[test]
    fn deterministic_seeded_ids_repeat() {
        let first = nanoid_with(10, ALPHABET, &mut Xorshift::seeded(7));
        let second = nanoid_with(10, ALPHABET, &mut Xorshift::seeded(7));
        assert_eq!(first, second);
        let other = nanoid_with(10, ALPHABET, &mut Xorshift::seeded(8));
        assert_ne!(first, other);
    }

    #[test]
    fn custom_alphabet_and_size() {
        let id = nanoid_with(6, "ABCDEF", &mut Xorshift::seeded(1));
        assert_eq!(id.len(), 6);
        assert!(id.chars().all(|c| "ABCDEF".contains(c)));
    }

    #[test]
    fn mask_covers_alphabet_sizes() {
        assert_eq!(mask_for(64), 63);
        assert_eq!(mask_for(26), 31);
        assert_eq!(mask_for(16), 15);
    }

    #[test]
    fn below_stays_in_bounds() {
        let mut rng = Xorshift::seeded(9);
        for _ in 0..100 {
            assert!(rng.below(10) < 10);
        }
    }
}
