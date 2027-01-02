// Runs three motors while a button is held, from a pin of 5 V.
const int GATE_PIN = 3;
const int BUTTON_PIN = 2;

void setup() {
  pinMode(GATE_PIN, OUTPUT);
  pinMode(BUTTON_PIN, INPUT_PULLUP);
}

void loop() {
  digitalWrite(GATE_PIN, digitalRead(BUTTON_PIN) == LOW ? HIGH : LOW);
}
