// A word, and under it the seconds since it was turned on, with a heart that
// the display does not have.
#include <LiquidCrystal.h>

LiquidCrystal lcd(12, 11, 5, 4, 3, 2);
byte heart[] = {0b00000, 0b01010, 0b11111, 0b11111, 0b01110, 0b00100, 0b00000, 0b00000};

void setup() {
  lcd.createChar(1, heart);
  lcd.begin(16, 2);
  lcd.print("Protobench ");
  lcd.write(1);
}

void loop() {
  lcd.setCursor(0, 1);
  lcd.print(millis() / 1000);
  lcd.print(" s");
}
