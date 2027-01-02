// A gauge on a display in colours, by the Adafruit ILI9341 and GFX libraries:
// the knob fills it, and only what changed is painted again.
//
//   8    RESET of the display
//   9    DC of the display
//   10   CS of the display
//   11   MOSI of the display
//   13   SCK of the display
//   A0   the knob

#include <Adafruit_ILI9341.h>

const int WIDE = 200;
const int TALL = 40;
const int LEFT = 20;
const int TOP = 140;

Adafruit_ILI9341 tft(10, 9, 8);
int shown = 0;

void setup() {
  tft.begin();
  tft.fillScreen(ILI9341_BLACK);
  tft.setTextColor(ILI9341_WHITE);
  tft.setTextSize(3);
  tft.setCursor(LEFT, 90);
  tft.print("Level");
  tft.drawRect(LEFT - 2, TOP - 2, WIDE + 4, TALL + 4, ILI9341_WHITE);
}

void loop() {
  int level = map(analogRead(A0), 0, 1023, 0, WIDE);
  if (level > shown) {
    tft.fillRect(LEFT + shown, TOP, level - shown, TALL, ILI9341_GREEN);
  } else if (level < shown) {
    tft.fillRect(LEFT + level, TOP, shown - level, TALL, ILI9341_BLACK);
  }
  shown = level;
}
