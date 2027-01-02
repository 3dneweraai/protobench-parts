// The same with the wire to the gate forgotten: the button is heard, and
// nothing turns.
const int BUTTON_PIN = 2;

void setup() {
  Serial.begin(9600);
  pinMode(BUTTON_PIN, INPUT_PULLUP);
}

void loop() {
  if (digitalRead(BUTTON_PIN) == LOW) {
    Serial.println("on");
    delay(200);
  }
}
