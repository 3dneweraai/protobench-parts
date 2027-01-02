// Shakes twice, every couple of seconds.
const int MOTOR_PIN = 3;

void buzz(int times) {
  for (int i = 0; i < times; i++) {
    digitalWrite(MOTOR_PIN, HIGH);
    delay(300);
    digitalWrite(MOTOR_PIN, LOW);
    delay(300);
  }
}

void setup() {
  Serial.begin(9600);
  pinMode(MOTOR_PIN, OUTPUT);
}

void loop() {
  buzz(2);
  Serial.println("told");
  delay(1500);
}
