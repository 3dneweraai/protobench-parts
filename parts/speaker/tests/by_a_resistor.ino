// The scale of C, half a second each.
const int NOTES[] = {262, 294, 330, 349};

void setup() {
  for (int note : NOTES) {
    tone(9, note);
    delay(500);
  }
  noTone(9);
}

void loop() {}
