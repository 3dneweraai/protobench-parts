//! What the chip reads for a temperature, a pressure and a humidity.
//!
//! A chip does not say degrees: it says what its converter read, and each has
//! its own numbers, written in it when it was made, by which a sketch works
//! the degrees out with the sums of its datasheet. Here it is done backwards:
//! from what the air is to what has to be read for those sums to give it.

/// The numbers of this one, as they are in its registers from 0x88 on: three
/// for the temperature, and nine for the pressure. They are of no chip in
/// particular, and like those of any.
pub(crate) const OWN: [i32; 12] = [
    28_485, 26_735, 50, 36_738, -10_635, 3_024, 6_980, -4, -7, 9_900, -10_230, 4_285,
];
/// The same for the humidity, which only the BME280 has.
pub(crate) const DAMP: [i32; 6] = [75, 362, 0, 315, 50, 30];

/// What its converter says when it is told not to measure.
pub(crate) const SKIPPED: u32 = 0x8_0000;
/// The same of the humidity, which has 16 bits and not 20.
pub(crate) const SKIPPED_DAMP: u32 = 0x8000;

fn own<const N: usize>(from: usize) -> [f64; N] {
    std::array::from_fn(|n| f64::from(OWN[from + n]))
}

/// The temperature that comes out of what was read, in parts of a degree that
/// the other two sums go by: 5,120 to one.
fn fine(read: f64) -> f64 {
    let [t1, t2, t3] = own(0);
    let more = read / 131_072.0 - t1 / 8_192.0;
    (read / 16_384.0 - t1 / 1_024.0) * t2 + more * more * t3
}

/// The same for the pressure, in pascals.
fn pascals(read: f64, fine: f64) -> f64 {
    let [p1, p2, p3, p4, p5, p6, p7, p8, p9] = own(3);
    let warm = fine / 2.0 - 64_000.0;
    let less = (warm * warm * p6 / 32_768.0 + warm * p5 * 2.0) / 4.0 + p4 * 65_536.0;
    let part = (p3 * warm * warm / 524_288.0 + p2 * warm) / 524_288.0;
    let part = (1.0 + part / 32_768.0) * p1;
    let rough = (1_048_576.0 - read - less / 4_096.0) * 6_250.0 / part;
    let more = p9 * rough * rough / 2_147_483_648.0 + rough * p8 / 32_768.0;
    rough + (more + p7) / 16.0
}

/// The same for the humidity, in percent.
fn percent(read: f64, fine: f64) -> f64 {
    let [h1, h2, h3, h4, h5, h6] = DAMP.map(f64::from);
    let warm = fine - 76_800.0;
    let by_heat = 1.0 + h6 / 67_108_864.0 * warm * (1.0 + h3 / 67_108_864.0 * warm);
    let rough = (read - (h4 * 64.0 + h5 / 16_384.0 * warm)) * (h2 / 65_536.0 * by_heat);
    rough * (1.0 - h1 * rough / 524_288.0)
}

/// The least that can be read, of so many bits, for which `is_past` holds: it
/// holds from some point on.
fn first(bits: u32, is_past: impl Fn(f64) -> bool) -> u32 {
    let mut read = 0;
    for bit in (0..bits).rev() {
        let more = read | 1 << bit;
        if !is_past(f64::from(more)) {
            read = more;
        }
    }
    read
}

/// What is read at so many degrees and hectopascals, and so damp, in 20, 20 and
/// 16 bits.
pub(crate) fn read(celsius: f64, hectopascals: f64, damp: Option<f64>) -> [u32; 3] {
    let warm = celsius * 5_120.0;
    [
        first(20, |read| fine(read) > warm),
        // The harder it is pressed, the less it reads.
        first(20, |read| pascals(read, warm) < hectopascals * 100.0),
        damp.map_or(0, |damp| first(16, |read| percent(read, warm) > damp)),
    ]
}
