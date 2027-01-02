#include <Adafruit_TCS34725.h>
Adafruit_TCS34725 eye(TCS34725_INTEGRATIONTIME_50MS, TCS34725_GAIN_4X);

void setup() {
  Serial.begin(115200);
  pinMode(4, OUTPUT);
  pinMode(2, INPUT_PULLUP);
  Serial.println(eye.begin() ? "found" : "nobody");
  eye.write8(TCS34725_PERS, TCS34725_PERS_NONE);
  eye.setIntLimits(0, 20000);
  eye.clearInterrupt();
  eye.setInterrupt(true);
}

void loop() {
  uint16_t red, green, blue, all;
  eye.getRawData(&red, &green, &blue, &all);
  // Its sum goes by the counts alone, whatever the gain and the time: with
  // these two it says about half of what there is.
  Serial.print(eye.calculateLux(red, green, blue));
  // None in a row is every measure: it is told of each, in limits or not.
  Serial.println(digitalRead(2) ? " lux" : " lux, told");
  delay(200);
}
