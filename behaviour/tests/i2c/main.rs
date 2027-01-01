//! What is on an I²C bus, byte by byte, as a master on it finds each.

mod bus;
#[path = "../wires/mod.rs"]
mod wires;

mod aht20;
mod bh1750;
mod bme280;
mod hmc5883l;
mod lm75a;
mod qmc5883l;
mod sht31;
mod tcs34725;
mod vl53l0x;
