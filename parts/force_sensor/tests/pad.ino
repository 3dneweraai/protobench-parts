// Says each touch once, with how hard it was, and sounds it.
const int PAD = A0;
const int BUZZER = 8;
const int TOUCH = 100;

void setup() {
  Serial.begin(9600);
}

void loop() {
  int most = 0;
  int reading = analogRead(PAD);
  while (reading > TOUCH) {
    if (reading > most) most = reading;
    delay(5);
    reading = analogRead(PAD);
  }
  if (most > 0) {
    Serial.println(most > 700 ? "hard" : "light");
    tone(BUZZER, most > 700 ? 880 : 440, 100);
  }
}
