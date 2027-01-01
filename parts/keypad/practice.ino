#include <Keypad.h>
char keys[] = "123A456B789C*0#D";
byte rows[] = {9, 8, 7, 6};
byte columns[] = {5, 4, 3, 2};
Keypad pad(keys, rows, columns, 4, 4);

void setup() { Serial.begin(9600); }

void loop() {
  char key = pad.getKey();
  if (key) Serial.println(key);
}
