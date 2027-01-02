#include <Adafruit_PWMServoDriver.h>
Adafruit_PWMServoDriver servos;

void setup() {
  servos.begin();
  servos.setPWMFreq(50);
}

void loop() {
  servos.writeMicroseconds(0, 1000);
  delay(1000);
  servos.writeMicroseconds(0, 2000);
  delay(1000);
}
