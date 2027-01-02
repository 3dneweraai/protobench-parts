// Green, yellow and red, and for how long.
const int LIGHTS[] = {9, 10, 11};
const int TIMES[] = {3000, 1000, 3000};

void setup() {
  for (int pin : LIGHTS) pinMode(pin, OUTPUT);
}

void loop() {
  for (int n = 0; n < 3; n++) {
    digitalWrite(LIGHTS[n], HIGH);
    delay(TIMES[n]);
    digitalWrite(LIGHTS[n], LOW);
  }
}
