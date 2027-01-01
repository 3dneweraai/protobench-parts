#include <HX711.h>

HX711 scale;

void setup() {
  Serial.begin(9600);
  scale.begin(2, 3);
  scale.set_scale(430);
  scale.tare();
}

void loop() {
  Serial.println(scale.get_units(5), 0);
}
