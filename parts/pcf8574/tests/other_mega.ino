#include <Wire.h>
#include <PCF8574.h>
PCF8574 more(0x20);
volatile bool has_moved = false;

void moved() { has_moved = true; }

void setup() {
  Serial.begin(115200);
  pinMode(2, INPUT_PULLUP);
  attachInterrupt(digitalPinToInterrupt(2), moved, FALLING);
  Wire.begin();
  Serial.println(more.begin(0xFF) ? "found" : "nobody");
}

void loop() {
  if (!has_moved) return;
  has_moved = false;
  byte pins = more.read8();
  Serial.println(pins, BIN);
  more.write(0, !(pins & 1));
}
