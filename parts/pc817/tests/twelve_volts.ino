// The light of the board is on while there are 12 V on the other side.
const int HEARS_PIN = 2;

void setup() {
  pinMode(HEARS_PIN, INPUT);
  pinMode(LED_BUILTIN, OUTPUT);
}

void loop() {
  digitalWrite(LED_BUILTIN, digitalRead(HEARS_PIN) == LOW);
}
