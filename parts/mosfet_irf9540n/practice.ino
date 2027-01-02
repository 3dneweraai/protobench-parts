void setup() {
  // HIGH first, and it starts off.
  digitalWrite(3, HIGH);
  pinMode(3, OUTPUT);
}

void loop() {
  digitalWrite(3, LOW);
  delay(2000);
  digitalWrite(3, HIGH);
  delay(2000);
}
