void setup() {
  Serial.begin(9600);
}

void loop() {
  int reading = analogRead(A0);
  const char *said = "hard";
  if (reading < 600) said = "light touch";
  if (reading < 50) said = "nothing";
  Serial.println(said);
  delay(200);
}
