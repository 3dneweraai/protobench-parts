// Two servos that go to and fro, away from each other. They are fed by the
// cells, and only their signal comes from the board.
#include <Servo.h>

Servo left;
Servo right;

void setup() {
  left.attach(9);
  right.attach(10);
}

void loop() {
  left.write(30);
  right.write(150);
  delay(800);
  left.write(150);
  right.write(30);
  delay(800);
}
