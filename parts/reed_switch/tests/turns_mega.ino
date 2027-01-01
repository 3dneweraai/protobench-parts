// A magnet on a wheel closes the switch once a turn, and each time is counted
// by an interrupt.
const byte REED_PIN = 18;
volatile unsigned int turns = 0;

void countTurn() {
  static unsigned long last = 0;
  if (millis() - last > 20) turns++;  // Nothing turns that fast: it bounced.
  last = millis();
}

void setup() {
  Serial.begin(9600);
  pinMode(REED_PIN, INPUT_PULLUP);
  attachInterrupt(digitalPinToInterrupt(REED_PIN), countTurn, FALLING);
}

void loop() {
  static unsigned int told = 0;
  noInterrupts();
  unsigned int now = turns;
  interrupts();
  if (now != told) {
    Serial.print("turns: ");
    Serial.println(now);
    told = now;
  }
}
