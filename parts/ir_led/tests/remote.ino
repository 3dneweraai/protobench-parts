// Turns a TV on or off: the command of a remote control, in the NEC code.
const int LED_PIN = 3;
const unsigned long POWER = 0x20DF10EF;

// Light that blinks 38,000 times a second, for so many millionths of one.
void mark(unsigned int us) {
  tone(LED_PIN, 38000);
  delayMicroseconds(us);
  noTone(LED_PIN);
  digitalWrite(LED_PIN, LOW);
}

void send(unsigned long code) {
  mark(9000);
  delayMicroseconds(4500);
  for (int bit = 31; bit >= 0; bit--) {
    mark(560);
    delayMicroseconds(bitRead(code, bit) ? 1690 : 560);
  }
  mark(560);
}

void setup() {
  Serial.begin(9600);
  pinMode(LED_PIN, OUTPUT);
}

void loop() {
  send(POWER);
  Serial.println("sent");
  delay(1000);
}
