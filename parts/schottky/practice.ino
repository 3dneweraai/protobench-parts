void setup() {
  Serial.begin(9600);
}

void loop() {
  float after = analogRead(A0) * 5.0 / 1023;
  Serial.print("It keeps ");
  Serial.print(5.0 - after);
  Serial.println(" V");
  delay(1000);
}
