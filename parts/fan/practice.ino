const int FAN_PIN = 3;

void setup() {
  pinMode(FAN_PIN, OUTPUT);
}

void loop() {
  digitalWrite(FAN_PIN, HIGH);
  delay(5000);
  digitalWrite(FAN_PIN, LOW);
  delay(5000);
}
