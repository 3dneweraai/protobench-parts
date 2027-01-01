void setup() {
  Serial.begin(9600);
}

void loop() {
  int reading = analogRead(A0);

  if (reading < 50) Serial.println("nothing");
  else if (reading < 600) Serial.println("light touch");
  else Serial.println("hard");
  delay(200);
}
