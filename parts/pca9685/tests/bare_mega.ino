#include <Wire.h>

void set(byte from, byte value) {
  Wire.beginTransmission(0x40);
  Wire.write(from);
  Wire.write(value);
  Wire.endTransmission();
}

void pulse(byte output, unsigned int down) {
  Wire.beginTransmission(0x40);
  Wire.write(6 + 4 * output);
  Wire.write(0);
  Wire.write(0);
  Wire.write(down & 0xFF);
  Wire.write(down >> 8);
  Wire.endTransmission();
}

void setup() {
  Wire.begin();
  Wire.setClock(400000);
  set(0xFE, 121);
  set(0x00, 0x20);
  pulse(0, 205);
  pulse(15, 4095);
}

void loop() {
  delay(1500);
  pulse(0, 410);
}
