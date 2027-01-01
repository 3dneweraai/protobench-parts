// All eight of the switch at once, as a byte.
const byte PINS[] = {2, 3, 4, 5, 6, 7, 8, 9};

int readAll() {
  int value = 0;
  for (byte i = 0; i < 8; i++) {
    if (digitalRead(PINS[i]) == LOW) value |= 1 << i;
  }
  return value;
}

void setup() {
  Serial.begin(9600);
  for (byte pin : PINS) pinMode(pin, INPUT_PULLUP);
}

void loop() {
  static int last = -1;
  int value = readAll();
  if (value != last) {
    Serial.println(value, BIN);
    last = value;
  }
}
