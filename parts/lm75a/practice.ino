#include <Wire.h>

void setup() {
  Serial.begin(9600);
  Wire.begin();
}

void loop() {
  Wire.beginTransmission(0x48);
  Wire.write(0);
  Wire.endTransmission();
  Wire.requestFrom(0x48, 2);
  int high = Wire.read();
  int low = Wire.read();
  int eighths = (int16_t)(high << 8 | low) >> 5;
  Serial.println(eighths / 8.0);
  delay(500);
}
