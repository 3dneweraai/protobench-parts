const int PWMA = 5;
const int AIN1 = 3;
const int AIN2 = 4;
const int STBY = 6;

void setup() {
  pinMode(PWMA, OUTPUT);
  pinMode(AIN1, OUTPUT);
  pinMode(AIN2, OUTPUT);
  pinMode(STBY, OUTPUT);
  digitalWrite(STBY, HIGH);
}

void turn(bool forwards) {
  digitalWrite(AIN1, forwards);
  digitalWrite(AIN2, !forwards);
  for (int speed = 80; speed < 255; speed += 25) {
    analogWrite(PWMA, speed);
    delay(300);
  }
  analogWrite(PWMA, 0);
  delay(500);
}

void loop() {
  turn(true);
  turn(false);
}
