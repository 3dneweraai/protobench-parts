//! What the chips that drive glasses of dots that shine have in common: their
//! memory has a byte for each column of eight dots, the lowest bit at the top,
//! and eight rows of these, the pages.

/// How a glass has its dots: words of 32 in a row, the lowest bit at the left.
pub type Row = [u32; 4];

/// The 64 rows of a memory. `eight` gives the bytes of a page for eight
/// columns of the glass side by side, by the page and by which eight, with the
/// leftmost in the lowest byte.
pub fn rows(eight: impl Fn(usize, usize) -> u64) -> [Row; 64] {
    let mut rows = [[0; 4]; 64];
    for page in 0..8 {
        for group in 0..16 {
            let turned = turned(eight(page, group)).to_le_bytes();
            for (row, byte) in rows[page * 8..].iter_mut().zip(turned) {
                row[group / 4] |= u32::from(byte) << (group % 4 * 8);
            }
        }
    }
    rows
}

/// Eight bytes of eight bits turned over: bit `n` of byte `m` is bit `m` of
/// byte `n`.
fn turned(mut x: u64) -> u64 {
    for (by, mask) in [
        (7, 0x00aa_00aa_00aa_00aa),
        (14, 0x0000_cccc_0000_cccc),
        (28, 0x0000_0000_f0f0_f0f0),
    ] {
        let t = (x ^ (x >> by)) & mask;
        x ^= t ^ (t << by);
    }
    x
}

/// Puts in a memory whatever was left in each bit: the same noise every time,
/// so that a run is the same run again.
pub fn noise(memory: &mut [u8]) {
    let mut noise = 0x2545_f491_u32;
    for byte in memory {
        noise ^= noise << 13;
        noise ^= noise >> 17;
        noise ^= noise << 5;
        *byte = noise.to_le_bytes()[1];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_byte_is_eight_dots_down() {
        // The third column of page 1 has its top dot and its bottom one, and
        // the last column of page 7 the bottom one.
        let rows = rows(|page, group| match (page, group) {
            (1, 0) => 0x81 << 16,
            (7, 15) => 0x80 << 56,
            _ => 0,
        });
        for (y, row) in rows.iter().enumerate() {
            let is = match y {
                8 | 15 => [1 << 2, 0, 0, 0],
                63 => [0, 0, 0, 1 << 31],
                _ => [0; 4],
            };
            assert_eq!(*row, is, "{y}");
        }
    }

    #[test]
    fn turned_twice_it_is_as_it_was() {
        let mut bytes = [0; 8];
        noise(&mut bytes);
        let x = u64::from_le_bytes(bytes);
        assert_ne!(turned(x), x);
        assert_eq!(turned(turned(x)), x);
    }
}
