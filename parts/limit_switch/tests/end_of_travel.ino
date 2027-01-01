// The normally closed contact: a push and a broken wire both stop the motor.
const int MOTOR_PIN = 9;
const int LIMIT_PIN = 2;

void setup() {
  Serial.begin(9600);
  pinMode(MOTOR_PIN, OUTPUT);
  pinMode(LIMIT_PIN, INPUT_PULLUP);
  Serial.println("going");
  analogWrite(MOTOR_PIN, 200);
}

void loop() {
  if (digitalRead(LIMIT_PIN) == HIGH) {
    analogWrite(MOTOR_PIN, 0);
    Serial.println("at the end");
    while (true) {}
  }
}
