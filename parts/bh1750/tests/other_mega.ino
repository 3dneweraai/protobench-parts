#include <hp_BH1750.h>
hp_BH1750 light;

void setup() {
  Serial.begin(115200);
  Serial.println(light.begin(BH1750_TO_GROUND) ? "found" : "nobody");
}

void loop() {
  // The shortest its window can be open for.
  light.start(BH1750_QUALITY_HIGH, 31);
  Serial.println(light.getLux());
  delay(100);
}
