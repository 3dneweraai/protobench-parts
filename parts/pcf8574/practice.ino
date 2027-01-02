#include <Wire.h>

void setup() {
  Wire.begin();
}

void loop() {
  for (byte pin = 0; pin < 8; pin++) {
    Wire.beginTransmission(0x20);
    Wire.write(~(1 << pin));
    Wire.endTransmission();
    delay(150);
  }
}
