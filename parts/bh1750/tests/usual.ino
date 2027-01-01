#include <Wire.h>
#include <BH1750.h>
BH1750 light;

void setup() {
  Serial.begin(115200);
  Wire.begin();
  Serial.println(light.begin() ? "found" : "nobody");
}

void loop() {
  if (light.measurementReady()) Serial.println(light.readLightLevel());
}
