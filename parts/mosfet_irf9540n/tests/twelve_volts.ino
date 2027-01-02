// The mistake: with 12 V on the source, the 5 V of the pin do not turn it off.
const int GATE_PIN = 3;
const int BUTTON_PIN = 2;

void setup() {
  // High before it is an output: it starts off.
  digitalWrite(GATE_PIN, HIGH);
  pinMode(GATE_PIN, OUTPUT);
  pinMode(BUTTON_PIN, INPUT_PULLUP);
}

void loop() {
  digitalWrite(GATE_PIN, digitalRead(BUTTON_PIN) == LOW ? LOW : HIGH);
}
