//! The byte that goes after others on a bus, by which whoever reads them
//! tells whether they came whole.

/// That of `bytes`, by the polynomial 0x31, from where its chip starts: 0xff
/// in an SHT31 and an AHT20, 0 in an HTU21D.
#[must_use]
pub fn crc(start: u8, bytes: &[u8]) -> u8 {
    bytes.iter().fold(start, |sum, byte| {
        (0..8).fold(sum ^ byte, |sum, _| {
            let is_out = sum & 0x80 != 0;
            (sum << 1) ^ if is_out { 0x31 } else { 0 }
        })
    })
}

#[cfg(test)]
mod tests {
    use super::crc;

    /// What the datasheets give as an example.
    #[test]
    fn as_the_datasheets_say() {
        assert_eq!(crc(0xff, &[0xbe, 0xef]), 0x92);
        assert_eq!(crc(0, &[0xdc]), 0x79);
        assert_eq!(crc(0, &[0x68, 0x3a]), 0x7c);
    }
}
