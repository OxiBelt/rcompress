//! Adler-32 (RFC 1950 section 8.2).

/// The modulus: the largest prime below 2^16.
const BASE: u32 = 65_521;

/// The block length of zlib's `NMAX`: the per-lane sums of a block stay far
/// below 2^32.
const NMAX: usize = 5_552;

/// An incremental Adler-32 (the zlib stream checksum, RFC 1950).
///
/// ```
/// use titanium_press::checksum::Adler32;
///
/// let mut adler = Adler32::new();
/// adler.update(b"Wiki");
/// adler.update(b"pedia");
/// assert_eq!(adler.value(), 0x11E6_0398);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Adler32 {
    /// The sum of the bytes plus one, modulo [`BASE`].
    a: u32,
    /// The sum of the successive values of `a`, modulo [`BASE`].
    b: u32,
}

impl Default for Adler32 {
    fn default() -> Self {
        Self::new()
    }
}

impl Adler32 {
    /// The Adler-32 of the empty input, 1.
    #[must_use]
    pub const fn new() -> Self {
        Self { a: 1, b: 0 }
    }

    /// Continues from a finished Adler-32 value, as [`Adler32::value`]
    /// gives it.
    #[must_use]
    pub const fn from_value(value: u32) -> Self {
        Self {
            a: value & 0xffff,
            b: value >> 16,
        }
    }

    /// The Adler-32 of `data` in one call.
    #[must_use]
    pub fn checksum(data: &[u8]) -> u32 {
        let mut adler = Self::new();
        adler.update(data);
        adler.value()
    }

    /// Feeds `data`.
    pub fn update(&mut self, data: &[u8]) {
        // PROBE: SIMD Adler-32 (AVX2/AVX-512) through simd-adler32, to
        // measure what a documented unsafe exception would buy.
        let mut hasher = simd_adler32::Adler32::from_checksum(self.value());
        hasher.write(data);
        let value = hasher.finish();
        self.a = value & 0xffff;
        self.b = value >> 16;
    }

    /// The Adler-32 of the bytes fed so far.
    #[must_use]
    pub const fn value(&self) -> u32 {
        (self.b << 16) | self.a
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reference(data: &[u8]) -> u32 {
        let (mut a, mut b) = (1u32, 0u32);
        for &byte in data {
            a = (a + u32::from(byte)) % BASE;
            b = (b + a) % BASE;
        }
        (b << 16) | a
    }

    #[test]
    fn check_values() {
        assert_eq!(Adler32::checksum(b""), 1);
        assert_eq!(Adler32::checksum(b"Wikipedia"), 0x11E6_0398);
        assert_eq!(
            Adler32::checksum(&[0xff; NMAX * 3 + 5]),
            reference(&[0xff; NMAX * 3 + 5])
        );
    }

    #[test]
    fn matches_reference_for_every_length_and_split() {
        let data: Vec<u8> = (0u32..12_000).map(|i| (i * 31 + i / 7) as u8).collect();
        for len in (0..300).chain([NMAX - 1, NMAX, NMAX + 1, 11_999]) {
            let want = reference(&data[..len]);
            assert_eq!(Adler32::checksum(&data[..len]), want, "length {len}");
            for split in [1, len / 3, len.saturating_sub(2)] {
                let split = split.min(len);
                let mut adler = Adler32::new();
                adler.update(&data[..split]);
                let mut adler = Adler32::from_value(adler.value());
                adler.update(&data[split..len]);
                assert_eq!(adler.value(), want, "length {len} split {split}");
            }
        }
    }
}
