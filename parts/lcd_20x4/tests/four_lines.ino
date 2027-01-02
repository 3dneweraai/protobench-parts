#include <LiquidCrystal_I2C.h>
LiquidCrystal_I2C lcd(0x27, 20, 4);

void setup() {
  lcd.init();
  lcd.backlight();
  for (int line = 0; line < 4; line++) {
    lcd.setCursor(0, line);
    lcd.print("This is line ");
    lcd.print(line + 1);
    lcd.setCursor(19, line);
    lcd.print("*");
  }
  delay(500);
  lcd.clear();
  lcd.print("One that runs past the end");
}

void loop() {}
