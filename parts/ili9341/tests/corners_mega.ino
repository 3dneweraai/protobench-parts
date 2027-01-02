// The four ways up of a display in colours, by the Adafruit ILI9341 and GFX
// libraries: each paints a corner of its own, and then all of it is inverted.
//
//   8    RESET of the display
//   9    DC of the display
//   10   CS of the display
//   51   MOSI of the display
//   52   SCK of the display

#include <Adafruit_ILI9341.h>

Adafruit_ILI9341 tft(10, 9, 8);

const uint16_t COLORS[] = {
  ILI9341_RED, ILI9341_GREEN, ILI9341_YELLOW, ILI9341_WHITE
};

void setup() {
  tft.begin();
  tft.fillScreen(ILI9341_BLUE);
  for (int way = 0; way < 4; way++) {
    tft.setRotation(way);
    tft.fillRect(0, 0, 40, 20, COLORS[way]);
  }
  delay(1000);
  tft.invertDisplay(true);
}

void loop() {}
