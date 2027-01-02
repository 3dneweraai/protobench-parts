#include <Wire.h>

void setup() {
  Serial.begin(115200);
  Wire.begin();
  Wire.beginTransmission(0x1E);
  Wire.write(10);
  Wire.endTransmission();
  Wire.requestFrom(0x1E, 3);
  while (Wire.available()) Serial.write(Wire.read());
  Serial.println();
}

void loop() {
  // Once.
  Wire.beginTransmission(0x1E);
  Wire.write(2);
  Wire.write(1);
  Wire.endTransmission();
  delay(7);
  Wire.beginTransmission(0x1E);
  Wire.write(3);
  Wire.endTransmission();
  Wire.requestFrom(0x1E, 6);
  for (int i = 0; i < 3; i++) {
    int high = Wire.read();
    Serial.print(high << 8 | Wire.read());
    Serial.print(i < 2 ? " " : "\n");
  }
  delay(100);
}
