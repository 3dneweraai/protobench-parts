void setup() {
  Serial.begin(9600);
}

void loop() {
  Serial.print(analogRead(A0) * 5.0 / 1023);
  Serial.println(" V");
  delay(500);
}
