// Runs a motor while a button is held, with a module between the two.
const int GATE_PIN = 3;
const int BUTTON_PIN = 2;

void setup() {
  pinMode(GATE_PIN, OUTPUT);
  pinMode(BUTTON_PIN, INPUT_PULLUP);
}

void loop() {
  digitalWrite(GATE_PIN, digitalRead(BUTTON_PIN) == LOW ? HIGH : LOW);
}
