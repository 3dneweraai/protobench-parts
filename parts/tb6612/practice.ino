bool forwards = true;

void setup() {
  for (int pin = 3; pin <= 6; pin++) {
    pinMode(pin, OUTPUT);
  }
  digitalWrite(6, HIGH);  // STBY: awake.
  analogWrite(5, 150);
}

void loop() {
  digitalWrite(3, forwards);
  digitalWrite(4, !forwards);
  forwards = !forwards;
  delay(2000);
}
