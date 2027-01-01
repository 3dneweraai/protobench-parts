// Counts the turns of a wheel with a magnet on it.
const int SENSOR_PIN = 18;

volatile unsigned long turns = 0;

void count() {
  turns++;
}

void setup() {
  Serial.begin(9600);
  pinMode(SENSOR_PIN, INPUT_PULLUP);
  attachInterrupt(digitalPinToInterrupt(SENSOR_PIN), count, FALLING);
}

void loop() {
  static unsigned long told = 0;
  noInterrupts();
  unsigned long now = turns;
  interrupts();
  if (now != told) Serial.println(now);
  told = now;
}
