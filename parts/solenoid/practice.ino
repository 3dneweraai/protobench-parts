const int SOLENOID_PIN = 3;

void setup() {
  pinMode(SOLENOID_PIN, OUTPUT);
}

void loop() {
  digitalWrite(SOLENOID_PIN, HIGH);
  delay(200);
  digitalWrite(SOLENOID_PIN, LOW);
  delay(1800);
}
