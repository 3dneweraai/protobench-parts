#include <SPI.h>

void setup() {
  pinMode(10, OUTPUT);
  SPI.begin();
}

void loop() {
  SPI.transfer(1 << (millis() / 100 % 8));
  digitalWrite(10, HIGH);
  digitalWrite(10, LOW);
}
