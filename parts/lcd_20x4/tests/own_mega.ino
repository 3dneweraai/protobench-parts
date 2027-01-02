#include <LiquidCrystal_I2C.h>
LiquidCrystal_I2C lcd(0x27, 20, 4);
byte bar[8] = {31, 31, 31, 31, 31, 31, 31, 31};

void setup() {
  lcd.init();
  lcd.backlight();
  lcd.createChar(1, bar);
  lcd.setCursor(0, 3);
}

void loop() {
  static int n = 0;
  if (n < 20) {
    lcd.write(n % 2 ? 1 : 'A' + n);
    n++;
  }
  delay(20);
}
