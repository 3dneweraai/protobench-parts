// The mistake: 3.3 V, as an ESP32 gives, light its LED and turn nothing. Here
// the 330 ohms, with what SIG takes, bring the 5 V of the pin down to that.
const int GATE_PIN = 3;
const int BUTTON_PIN = 2;

void setup() {
  pinMode(GATE_PIN, OUTPUT);
  pinMode(BUTTON_PIN, INPUT_PULLUP);
}

void loop() {
  digitalWrite(GATE_PIN, digitalRead(BUTTON_PIN) == LOW ? HIGH : LOW);
}
