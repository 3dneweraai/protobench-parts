const int PINS[] = {2, 3, 4, 5, 6, 7, 8, 9};

void setup() {
  Serial.begin(9600);
  for (int pin : PINS) pinMode(pin, INPUT_PULLUP);
}

void loop() {
  int number = 0;
  for (int i = 0; i < 8; i++) {
    if (digitalRead(PINS[i]) == LOW) number += 1 << i;
  }
  Serial.println(number);
  delay(500);
}
