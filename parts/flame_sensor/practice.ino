const int FLAME_PIN = 2;
const int LEVEL_PIN = A0;

void setup() {
  Serial.begin(9600);
  pinMode(FLAME_PIN, INPUT);
}

void loop() {
  // LOW is a flame. The nearer it is, the lower the reading.
  if (digitalRead(FLAME_PIN) == LOW) {
    Serial.print("Fire! ");
    Serial.println(1023 - analogRead(LEVEL_PIN));
  }
  delay(200);
}
