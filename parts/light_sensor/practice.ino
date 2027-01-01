void setup() {
  pinMode(LED_BUILTIN, OUTPUT);
}

void loop() {
  bool dark = analogRead(A0) < 300;
  digitalWrite(LED_BUILTIN, dark);
  delay(100);
}
