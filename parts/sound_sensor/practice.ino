const int SOUND_PIN = 2;
bool isOn = false;

void setup() {
  pinMode(SOUND_PIN, INPUT);
  pinMode(LED_BUILTIN, OUTPUT);
}

void loop() {
  if (digitalRead(SOUND_PIN) == LOW) {
    isOn = !isOn;
    digitalWrite(LED_BUILTIN, isOn);
    // The rest of the same clap.
    delay(300);
  }
}
