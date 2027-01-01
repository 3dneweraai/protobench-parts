// All eight of the switch at once, as a byte.
// On a Mega, pins 22 to 29 are PORTA, from its first bit to its last.

void setup() {
  Serial.begin(9600);
  DDRA = 0;
  PORTA = 0xFF;  // The pull-ups.
  delay(1);
}

void loop() {
  static int last = -1;
  int value = (byte)~PINA;
  if (value != last) {
    Serial.println(value, BIN);
    last = value;
  }
}
