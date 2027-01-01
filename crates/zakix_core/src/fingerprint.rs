//! L'impronta di una partita: un numero solo per dire che due macchine hanno giocato uguale.

/// FNV-1a a 32 bit. Ogni valore entra in little-endian, qualunque sia l'ordine dei byte del processore.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fingerprint(u32);

impl Fingerprint {
    const OFFSET: u32 = 0x811C_9DC5;
    const PRIME: u32 = 0x0100_0193;

    /// Un'impronta vuota.
    #[must_use]
    pub const fn new() -> Self {
        Self(Self::OFFSET)
    }

    /// Aggiunge un byte.
    pub fn mix_byte(&mut self, value: u8) {
        self.0 = (self.0 ^ u32::from(value)).wrapping_mul(Self::PRIME);
    }

    /// Aggiunge un numero a 16 bit.
    pub fn mix(&mut self, value: i16) {
        for byte in value.to_le_bytes() {
            self.mix_byte(byte);
        }
    }

    /// Il valore dell'impronta.
    #[must_use]
    pub const fn value(self) -> u32 {
        self.0
    }
}

impl Default for Fingerprint {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_known_bytes_when_mixing_them_then_the_value_is_the_published_one() {
        let mut fingerprint = Fingerprint::default();
        for byte in *b"foobar" {
            fingerprint.mix_byte(byte);
        }

        assert_eq!(fingerprint.value(), 0xBF9C_F968);
    }

    #[test]
    fn given_a_number_when_mixing_it_then_its_low_byte_goes_first() {
        let mut number = Fingerprint::new();
        number.mix(0x6F66);
        let mut bytes = Fingerprint::new();
        bytes.mix_byte(0x66);
        bytes.mix_byte(0x6F);

        assert_eq!(number, bytes);
    }
}
