#include <Adafruit_VL53L0X.h>
Adafruit_VL53L0X laser;

void setup() {
  Serial.begin(9600);
  laser.begin();
  laser.startRangeContinuous();
}

void loop() {
  if (laser.isRangeComplete()) {
    int far = laser.readRange();
    Serial.println(far);
  }
}
