//! A display of two lines of sixteen characters, on an I²C bus.

use protobench_part::part;

/// All of it is in what these displays share.
type Lcd = hd44780::Lcd<16, 2, 40, 32>;

part!(Lcd);
