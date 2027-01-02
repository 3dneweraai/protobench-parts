#include <Wire.h>
#include <U8g2lib.h>
U8G2_SH1106_128X64_NONAME_F_HW_I2C oled(U8G2_R0);

void setup() {
  oled.begin();
  oled.drawBox(0, 20, 30, 10);
  oled.sendBuffer();
  delay(300);
  oled.setPowerSave(1);
}

void loop() {}
