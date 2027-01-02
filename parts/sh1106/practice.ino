#include <Adafruit_SH110X.h>
Adafruit_SH1106G oled(128, 64, &Wire, -1);

void setup() {
  oled.begin(0x3C);
  oled.clearDisplay();
  oled.setTextColor(SH110X_WHITE);
  oled.print("Hello!");
  oled.display();
}

void loop() {}
