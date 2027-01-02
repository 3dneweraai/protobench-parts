// A segment on each pin from 2 to 11.
void setup() {
  for (int pin = 2; pin <= 11; pin++) {
    pinMode(pin, OUTPUT);
  }
}

void loop() {
  int reading = analogRead(A0);
  int lit = map(reading, 0, 1023, 0, 10);
  for (int n = 0; n < 10; n++) {
    digitalWrite(2 + n, n < lit);
  }
}
