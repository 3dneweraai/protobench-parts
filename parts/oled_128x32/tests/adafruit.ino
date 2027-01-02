#include <Adafruit_SSD1306.h>
Adafruit_SSD1306 oled(128, 32, &Wire, -1);

void setup() {
  Serial.begin(115200);
  Serial.println(oled.begin(SSD1306_SWITCHCAPVCC, 0x3C) ? "found" : "nobody");
  oled.clearDisplay();
  oled.fillRect(0, 24, 128, 8, SSD1306_WHITE);
  oled.drawPixel(0, 0, SSD1306_WHITE);
  oled.display();
  delay(300);
  oled.invertDisplay(true);
}

void loop() {}
