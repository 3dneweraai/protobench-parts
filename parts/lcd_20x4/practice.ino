#include <LiquidCrystal_I2C.h>
LiquidCrystal_I2C lcd(0x27, 20, 4);

void setup() {
  lcd.init();
  lcd.backlight();
  lcd.print("Hello!");
  lcd.setCursor(0, 3);
  lcd.print("The fourth line");
}

void loop() {}
