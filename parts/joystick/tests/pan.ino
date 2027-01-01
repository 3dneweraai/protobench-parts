// Says where the stick is, once for each move.
#include <Servo.h>

const int X_PIN = A0;
const int Y_PIN = A1;
const int BUTTON_PIN = 2;
const int SERVO_PIN = 9;

Servo arm;
String last;

void setup() {
  Serial.begin(9600);
  pinMode(BUTTON_PIN, INPUT_PULLUP);
  arm.attach(SERVO_PIN);
}

void loop() {
  int x = analogRead(X_PIN);
  int y = analogRead(Y_PIN);

  String now = "middle";
  if (x < 400) now = "left";
  else if (x > 624) now = "right";
  else if (y < 400) now = "up";
  else if (y > 624) now = "down";
  if (digitalRead(BUTTON_PIN) == LOW) now = "pressed";

  if (now != last) Serial.println(now);
  last = now;

  arm.write(map(x, 0, 1023, 0, 180));
  delay(20);
}
