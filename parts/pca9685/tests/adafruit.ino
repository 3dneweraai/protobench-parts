#include <Adafruit_PWMServoDriver.h>
Adafruit_PWMServoDriver servos;

void setup() {
  servos.begin();
  servos.setPWMFreq(50);
  servos.writeMicroseconds(0, 1500);
  servos.setPin(15, 4095);
}

void loop() {
  delay(1500);
  servos.writeMicroseconds(0, 1000);
  servos.setPin(15, 0);
  delay(1500);
  servos.writeMicroseconds(0, 2000);
  servos.setPin(15, 1024);
}
