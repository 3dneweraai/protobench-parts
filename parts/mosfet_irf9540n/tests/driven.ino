// A 2N7000 pulls the gate down: 12 V go on and off, and HIGH is what turns them on.
const int GATE_PIN = 3;
const int BUTTON_PIN = 2;

void setup() {
  pinMode(GATE_PIN, OUTPUT);
  pinMode(BUTTON_PIN, INPUT_PULLUP);
}

void loop() {
  digitalWrite(GATE_PIN, digitalRead(BUTTON_PIN) == LOW ? HIGH : LOW);
}
