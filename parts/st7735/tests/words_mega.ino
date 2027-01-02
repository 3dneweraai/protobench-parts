// Words on a display in colours, by the Adafruit ST7735 and GFX libraries, on
// its side and then turned over.
//
//   8    RESET of the display
//   9    A0 of the display
//   10   CS of the display
//   51   SDA of the display
//   52   SCK of the display

#include <Adafruit_ST7735.h>

Adafruit_ST7735 tft(10, 9, 8);

void setup() {
  tft.initR(INITR_BLACKTAB);
  tft.setRotation(1);
  tft.fillScreen(ST77XX_BLUE);
  tft.setTextSize(2);
  tft.print("Hello!");
  delay(1000);
  tft.setRotation(2);
  tft.fillScreen(ST77XX_RED);
  tft.fillRect(0, 0, 20, 10, ST77XX_WHITE);
}

void loop() {}
