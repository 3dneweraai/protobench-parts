// Counts from 0 to 9, a bit on each pin.
void setup() {
  for (int bit = 0; bit < 4; bit++) {
    pinMode(2 + bit, OUTPUT);
  }
}

void loop() {
  for (int number = 0; number < 10; number++) {
    for (int bit = 0; bit < 4; bit++) {
      digitalWrite(2 + bit, bitRead(number, bit));
    }
    delay(700);
  }
}
