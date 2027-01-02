const int CLOCK = 2;
const int RESET = 3;

void setup() {
  pinMode(CLOCK, OUTPUT);
  pinMode(RESET, OUTPUT);
  // It may wake up at any of them.
  digitalWrite(RESET, HIGH);
  digitalWrite(RESET, LOW);
}

void loop() {
  digitalWrite(CLOCK, HIGH);
  digitalWrite(CLOCK, LOW);
  delay(250);
}
