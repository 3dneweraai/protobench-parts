const int MOTOR_PIN = 3;

void buzz() {
  digitalWrite(MOTOR_PIN, HIGH);
  delay(150);
  digitalWrite(MOTOR_PIN, LOW);
  delay(150);
}

void setup() {
  pinMode(MOTOR_PIN, OUTPUT);
}

void loop() {
  buzz();
  buzz();
  delay(1700);
}
