#include <Servo.h>
Servo servo;

void setup() { servo.attach(9, 500, 2500); }

void loop() {
  servo.write(0);
  delay(1000);
  servo.write(180);
  delay(1000);
}
