// Gives a motor its + while a button is held: LOW on the gate is what does it.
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
