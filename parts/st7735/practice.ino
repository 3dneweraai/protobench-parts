#include <Adafruit_ST7735.h>
Adafruit_ST7735 tft(10, 9, 8);

void setup() {
  tft.initR(INITR_BLACKTAB);
  tft.fillScreen(ST77XX_BLUE);
  tft.setTextSize(2);
  tft.print("Hello!");
}

void loop() {}
