#include <Adafruit_TCS34725.h>
Adafruit_TCS34725 eye(TCS34725_INTEGRATIONTIME_50MS, TCS34725_GAIN_4X);

void setup() {
  Serial.begin(115200);
  Serial.println(eye.begin() ? "found" : "nobody");
}

void loop() {
  uint16_t red, green, blue, all;
  eye.getRawData(&red, &green, &blue, &all);
  if (!all) return;
  if (red > green && red > blue) Serial.print("red ");
  else if (green > blue) Serial.print("green ");
  else Serial.print("blue ");
  Serial.println(all);
}
