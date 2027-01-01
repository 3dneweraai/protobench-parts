#include <Servo.h>

// What A0 reads with the finger straight and bent at 90 degrees.
const int STRAIGHT = 668;
const int BENT = 440;

Servo finger;

void setup() {
  finger.attach(9);
}

void loop() {
  int reading = analogRead(A0);
  int degrees = map(reading, STRAIGHT, BENT, 0, 90);
  finger.write(constrain(degrees, 0, 90));
  delay(20);
}
