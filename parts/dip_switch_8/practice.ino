const int PINS[] = {2, 3, 4, 5, 6, 7, 8, 9};

void setup() {
  Serial.begin(9600);
  for (int p : PINS) pinMode(p, INPUT_PULLUP);
}

void loop() {
  int number = 0;
  for (int i = 0; i < 8; i++) {
    bool isOn = digitalRead(PINS[i]) == LOW;
    number += isOn << i;
  }
  Serial.println(number);
  delay(500);
}
