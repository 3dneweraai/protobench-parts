// Opens a latch for a second, every two seconds.
const int LATCH_PIN = 3;

void setup() {
  pinMode(LATCH_PIN, OUTPUT);
}

void loop() {
  digitalWrite(LATCH_PIN, HIGH);
  delay(1000);
  digitalWrite(LATCH_PIN, LOW);
  delay(1000);
}
