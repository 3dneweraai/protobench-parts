#include <Wire.h>
#include <BH1750.h>
BH1750 light;

void setup() {
  Serial.begin(9600);
  Wire.begin();
  light.begin();
}

void loop() {
  Serial.println(light.readLightLevel());
  delay(500);
}
