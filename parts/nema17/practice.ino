#include <AccelStepper.h>
AccelStepper axis(AccelStepper::DRIVER, 3, 4);

void setup() {
  axis.setMaxSpeed(600);
  axis.setAcceleration(1500);
}

void loop() {
  axis.runToNewPosition(200);
  delay(1000);
  axis.runToNewPosition(0);
  delay(1000);
}
