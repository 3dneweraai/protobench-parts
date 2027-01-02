void setup() {
  pinMode(3, OUTPUT);  // IN1
  pinMode(4, OUTPUT);  // IN2
}

void loop() {
  digitalWrite(3, HIGH);
  digitalWrite(4, LOW);
  analogWrite(5, 150);
  delay(2000);
  digitalWrite(3, LOW);
  digitalWrite(4, HIGH);
  delay(2000);
}
