// Counts from 0 to 9, a bit on each pin.
void setup() {
  for (int bit = 0; bit < 4; bit++) {
    pinMode(2 + bit, OUTPUT);
  }
}

void loop() {
  for (int n = 0; n < 10; n++) {
    for (int bit = 0; bit < 4; bit++) {
      digitalWrite(2 + bit, bitRead(n, bit));
    }
    delay(700);
  }
}
