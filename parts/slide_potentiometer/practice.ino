void setup() {
  pinMode(9, OUTPUT);
}

void loop() {
  int reading = analogRead(A0);
  analogWrite(9, map(reading, 0, 1023, 0, 255));
}
