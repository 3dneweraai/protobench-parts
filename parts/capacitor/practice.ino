void setup() {
  Serial.begin(9600);
  pinMode(8, OUTPUT);
}

void loop() {
  unsigned long start = micros();
  digitalWrite(8, HIGH);
  while (analogRead(A0) < 647) {}
  Serial.println(micros() - start);
  digitalWrite(8, LOW);
  delay(500);
}
