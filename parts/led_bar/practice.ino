// A segment on each pin from 2 to 11.
const int FIRST_PIN = 2;
const int SEGMENTS = 10;

void setup() {
  for (int i = 0; i < SEGMENTS; i++) pinMode(FIRST_PIN + i, OUTPUT);
}

void loop() {
  int lit = map(analogRead(A0), 0, 1023, 0, SEGMENTS);
  for (int i = 0; i < SEGMENTS; i++) digitalWrite(FIRST_PIN + i, i < lit);
}
