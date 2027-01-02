void setup() {
  Serial.begin(9600);
}

void loop() {
  float volts = analogRead(A0) * 5.0 / 1023;
  Serial.print(volts * 100);
  Serial.println(" C");
  delay(200);
}
