#include <Encoder.h>
Encoder knob(3, 2);

void setup() {
  Serial.begin(9600);
}

void loop() {
  Serial.println(knob.read() / 4);
  delay(100);
}
