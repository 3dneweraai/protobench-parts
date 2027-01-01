void setup() {
  Serial.begin(9600);
  analogWrite(9, 128);
}

void loop() {
  Serial.println(analogRead(A1) * 5.0 / 1023);
  delay(200);
}
