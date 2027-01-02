#include <Wire.h>

void put(byte where, byte what) {
  Wire.beginTransmission(0x0D);
  Wire.write(where);
  Wire.write(what);
  Wire.endTransmission();
}

void setup() {
  Serial.begin(115200);
  Wire.begin();
  pinMode(2, INPUT);
  put(0x0B, 0x01);
  // 10 times a second, up to 8 gauss.
  put(0x09, 0x11);
}

void loop() {
  if (!digitalRead(2)) return;
  Wire.beginTransmission(0x0D);
  Wire.write(0);
  Wire.endTransmission();
  Wire.requestFrom(0x0D, 6);
  int told[3];
  for (int &axis : told) {
    axis = Wire.read();
    axis |= Wire.read() << 8;
  }
  Serial.print(told[0]);
  Serial.print(" ");
  Serial.print(told[1]);
  Serial.print(" ");
  Serial.println(told[2]);
}
