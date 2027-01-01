#include <Servo.h>
Servo arm;

void setup() { arm.attach(9, 500, 2500); }

void loop() {
  arm.write(0);
  delay(1000);
  arm.write(180);
  delay(1000);
}
