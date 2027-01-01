#include <Adafruit_NeoPixel.h>
Adafruit_NeoPixel strip(8, 6);

void setup() { strip.begin(); }

void loop() {
  strip.clear();
  int n = millis() / 100 % 8;
  strip.setPixelColor(n, 0, 20, 80);
  strip.show();
}
