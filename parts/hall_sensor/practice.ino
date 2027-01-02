void setup() {
  Serial.begin(9600);
}

void loop() {
  // 2.5 V is no magnet; 18 mV a millitesla.
  float volts = analogRead(A0) * 5.0 / 1023;
  float field = (volts - 2.5) / 0.018;

  if (field > 3) Serial.print("south ");
  if (field < -3) Serial.print("north ");
  Serial.print(field);
  Serial.println(" mT");
  delay(200);
}
