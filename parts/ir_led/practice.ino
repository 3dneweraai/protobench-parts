const int LED_PIN = 3;

void setup() {
  pinMode(LED_PIN, OUTPUT);
}

void loop() {
  // 38,000 times a second, for 10 ms.
  tone(LED_PIN, 38000);
  delay(10);
  noTone(LED_PIN);
  delay(990);
}
