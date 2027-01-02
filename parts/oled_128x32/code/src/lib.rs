//! A display of 128 by 32 dots that shine, on an I²C bus.

use protobench_part::part;

/// All of it is in what these displays share.
type Oled = ssd1306::Oled<32>;

part!(Oled);
