const int TILT_PIN = 2;
const int BUZZER_PIN = 8;

void setup() {
  pinMode(TILT_PIN, INPUT_PULLUP);
  pinMode(BUZZER_PIN, OUTPUT);
}

void loop() {
  if (digitalRead(TILT_PIN) == HIGH) {
    delay(50);  // The balls tremble as they roll.
    if (digitalRead(TILT_PIN) == HIGH) {
      digitalWrite(BUZZER_PIN, HIGH);
      delay(1000);
    }
  }
  digitalWrite(BUZZER_PIN, LOW);
}
