#include <Wire.h>
#include <VL53L0X.h>
VL53L0X laser;

void setup() {
  Serial.begin(115200);
  Wire.begin();
  laser.setTimeout(500);
  pinMode(4, OUTPUT);
  Serial.println(laser.init() ? "found" : "nobody");
  digitalWrite(4, HIGH);
  delay(10);
  Serial.println(laser.init() ? "found now" : "nobody still");
  laser.setMeasurementTimingBudget(20000);
  laser.startContinuous();
}

void loop() {
  Serial.print(laser.readRangeContinuousMillimeters());
  Serial.println(laser.timeoutOccurred() ? " late" : " mm");
}
