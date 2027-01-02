void buzz() {
  digitalWrite(3, HIGH);
  delay(150);
  digitalWrite(3, LOW);
  delay(150);
}

void setup() {
  pinMode(3, OUTPUT);
}

void loop() {
  buzz();
  buzz();
  delay(1700);
}
