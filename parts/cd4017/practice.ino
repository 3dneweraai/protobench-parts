const int CLOCK = 2;
const int RESET = 3;

void setup() {
  pinMode(CLOCK, OUTPUT);
  pinMode(RESET, OUTPUT);
  digitalWrite(RESET, HIGH);  // To the first
  digitalWrite(RESET, LOW);
}

void loop() {
  digitalWrite(CLOCK, HIGH);
  digitalWrite(CLOCK, LOW);
  delay(100);
}
