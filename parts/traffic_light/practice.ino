const int GREEN = 9;
const int YELLOW = 10;
const int RED = 11;

void setup() {
  pinMode(GREEN, OUTPUT);
  pinMode(YELLOW, OUTPUT);
  pinMode(RED, OUTPUT);
}

// Only this one, for so long.
void show(int light, int ms) {
  digitalWrite(light, HIGH);
  delay(ms);
  digitalWrite(light, LOW);
}

void loop() {
  show(GREEN, 3000);
  show(YELLOW, 1000);
  show(RED, 3000);
}
