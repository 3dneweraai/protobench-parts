#include <Wire.h>

// A0 is high, so it is one further.
const byte ADDRESS = 0x51;

byte call(unsigned place, int value = -1) {
  Wire.beginTransmission(ADDRESS);
  Wire.write(place >> 8);
  Wire.write(place & 0xFF);
  if (value >= 0) Wire.write(value);
  return Wire.endTransmission();
}

byte look(unsigned place) {
  call(place);
  Wire.requestFrom(ADDRESS, (byte)1);
  return Wire.read();
}

void setup() {
  Serial.begin(115200);
  Wire.begin();
  Wire.setClock(400000);
  pinMode(7, OUTPUT);
  call(0x1234, 77);
  unsigned long began = micros();
  unsigned calls = 0;
  while (call(0x1234) != 0) calls++;
  unsigned long took = micros() - began;
  Serial.print(took / 1000);
  Serial.println(calls > 50 ? " ms, asked again" : " ms");
  Serial.println(look(0x1234));
  // Held high, its WP keeps what is there.
  digitalWrite(7, HIGH);
  call(0x1234, 5);
  delay(6);
  Serial.print("still ");
  Serial.println(look(0x1234));
}

void loop() {}
