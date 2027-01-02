// LOW pulls a relay, and HIGH lets it go.
const int RELAYS[] = {4, 5, 6, 7};

void setup() {
  for (int pin : RELAYS) {
    // HIGH first, so that none clicks as the board starts.
    digitalWrite(pin, HIGH);
    pinMode(pin, OUTPUT);
  }
}

void loop() {
  for (int pin : RELAYS) {
    digitalWrite(pin, LOW);
    delay(1000);
    digitalWrite(pin, HIGH);
    delay(1000);
  }
}
