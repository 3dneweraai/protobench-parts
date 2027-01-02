#include <Wire.h>
#include <U8g2lib.h>
U8G2_SSD1306_128X32_UNIVISION_F_HW_I2C oled(U8G2_R0);

void setup() {
  oled.begin();
  oled.drawBox(98, 22, 30, 10);
  oled.sendBuffer();
  delay(300);
  oled.setPowerSave(1);
}

void loop() {}
