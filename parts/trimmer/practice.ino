void setup() {
  Serial.begin(9600);
}

void loop() {
  float volts = analogRead(A0) * 5.0 / 1023;
  Serial.print(volts);
  Serial.println(" V");
  delay(500);
}
