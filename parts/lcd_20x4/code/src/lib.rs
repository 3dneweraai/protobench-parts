//! A display of four lines of twenty characters, on an I²C bus.

use protobench_part::part;

/// All of it is in what these displays share.
type Lcd = hd44780::Lcd<20, 4, 100, 80>;

part!(Lcd);
