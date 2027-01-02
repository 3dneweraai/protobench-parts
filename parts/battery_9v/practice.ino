void setup() {
  Serial.begin(9600);
}

void loop() {
  // Two equal resistors leave half of it.
  float half = analogRead(A0) * 5.0 / 1023;
  Serial.println(half * 2);
  delay(1000);
}
