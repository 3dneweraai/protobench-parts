#include <Adafruit_ILI9341.h>
Adafruit_ILI9341 tft(10, 9, 8);

void setup() {
  tft.begin();
  tft.fillScreen(ILI9341_BLUE);
  tft.setTextSize(2);
  tft.print("Hello!");
}

void loop() {}
