// Two MOSFETs of different kinds on the same 3.3 V, which is what a pin of an
// ESP32 gives: here two resistors make it of the 5 V of an Uno.
const int GATE_PIN = 3;
const int BUTTON_PIN = 2;

void setup() {
  pinMode(GATE_PIN, OUTPUT);
  pinMode(BUTTON_PIN, INPUT_PULLUP);
}

void loop() {
  digitalWrite(GATE_PIN, digitalRead(BUTTON_PIN) == LOW ? HIGH : LOW);
}
