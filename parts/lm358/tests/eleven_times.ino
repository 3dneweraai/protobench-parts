// Says what goes in and what comes out.
void setup() {
  Serial.begin(9600);
}

void loop() {
  Serial.print(analogRead(A1) * 5.0 / 1023);
  Serial.print(" V in, ");
  Serial.print(analogRead(A0) * 5.0 / 1023);
  Serial.println(" V out");
  delay(200);
}
