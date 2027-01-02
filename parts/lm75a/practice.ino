#include <Wire.h>

void setup() {
  Serial.begin(9600);
  Wire.begin();
}

void loop() {
  Wire.requestFrom(0x48, 2);
  int high = Wire.read();
  int low = Wire.read();
  int raw = (int16_t)(high << 8 | low) >> 5;
  Serial.println(raw / 8.0);
  delay(500);
}
