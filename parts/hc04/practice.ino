// Its input down and up, and what comes out.
void setup() {
  Serial.begin(9600);
  pinMode(2, OUTPUT);
}

void loop() {
  for (int level = 0; level < 2; level++) {
    digitalWrite(2, level);
    delay(500);
    Serial.print(String(level) + ": ");
    Serial.println(digitalRead(4));
  }
}
