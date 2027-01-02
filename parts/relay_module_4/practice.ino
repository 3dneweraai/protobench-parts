const int RELAYS[] = {4, 5, 6, 7};

void setup() {
  for (int pin : RELAYS) {
    digitalWrite(pin, HIGH);  // None clicks
    pinMode(pin, OUTPUT);
  }
}

void loop() {
  for (int pin : RELAYS) {
    digitalWrite(pin, LOW);  // LOW pulls it
    delay(1000);
    digitalWrite(pin, HIGH);
    delay(1000);
  }
}
