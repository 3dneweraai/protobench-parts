void setup() {
  Serial.begin(9600);
}

void loop() {
  float volts = analogRead(A0) * 5.0 / 1023;
  if (volts < 3.5) Serial.print("Charge it ");
  Serial.println(volts);
  delay(1000);
}
