//! What is on an I²C bus, byte by byte, as a master on it finds each.

mod bus;
#[path = "../wires/mod.rs"]
mod wires;

mod aht20;
mod bh1750;
mod bme280;
mod lcd_20x4;
mod lm75a;
mod oled_128x32;
mod sh1106;
mod sht31;
