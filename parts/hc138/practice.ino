// Picks each of its eight outputs, one after the other.
void setup() {
  for (int pin = 2; pin <= 4; pin++) {
    pinMode(pin, OUTPUT);
  }
}

void loop() {
  for (int n = 0; n < 8; n++) {
    digitalWrite(2, bitRead(n, 0));
    digitalWrite(3, bitRead(n, 1));
    digitalWrite(4, bitRead(n, 2));
    delay(200);
  }
}
