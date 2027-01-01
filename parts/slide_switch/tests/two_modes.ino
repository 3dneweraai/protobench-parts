// The switch takes pin 2 to 5 V or to GND: no pull-up is needed.
const int MODE_PIN = 2;

void setup() {
  pinMode(MODE_PIN, INPUT);
  pinMode(LED_BUILTIN, OUTPUT);
}

void loop() {
  int wait = digitalRead(MODE_PIN) == HIGH ? 50 : 250;
  digitalWrite(LED_BUILTIN, !digitalRead(LED_BUILTIN));
  delay(wait);
}
