const int ENABLE = 5;
const int IN1 = 3;
const int IN2 = 4;

void setup() {
  pinMode(ENABLE, OUTPUT);
  pinMode(IN1, OUTPUT);
  pinMode(IN2, OUTPUT);
}

void turn(bool forwards) {
  digitalWrite(IN1, forwards);
  digitalWrite(IN2, !forwards);
  for (int speed = 80; speed < 255; speed += 25) {
    analogWrite(ENABLE, speed);
    delay(300);
  }
  analogWrite(ENABLE, 0);
  delay(500);
}

void loop() {
  turn(true);
  turn(false);
}
