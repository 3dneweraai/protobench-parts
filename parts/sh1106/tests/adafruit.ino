#include <Adafruit_SH110X.h>
Adafruit_SH1106G oled(128, 64, &Wire, -1);

void setup() {
  Serial.begin(115200);
  Serial.println(oled.begin(0x3C) ? "found" : "nobody");
  oled.clearDisplay();
  oled.fillRect(0, 0, 128, 8, SH110X_WHITE);
  oled.fillRect(127, 63, 1, 1, SH110X_WHITE);
  oled.display();
  delay(300);
  oled.invertDisplay(true);
}

void loop() {}
