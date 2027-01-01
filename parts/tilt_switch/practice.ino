void setup() {
  pinMode(2, INPUT_PULLUP);
  pinMode(LED_BUILTIN, OUTPUT);
}

void loop() {
  bool isTilted = digitalRead(2) == HIGH;
  digitalWrite(LED_BUILTIN, isTilted);
  delay(50);  // Lets the balls stop trembling.
}
