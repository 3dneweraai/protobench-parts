#include <Adafruit_VL53L0X.h>
Adafruit_VL53L0X laser;

void setup() {
  Serial.begin(115200);
  Serial.println(laser.begin() ? "found" : "nobody");
}

void loop() {
  VL53L0X_RangingMeasurementData_t told;
  laser.rangingTest(&told, false);
  if (told.RangeStatus == 4) {
    Serial.println("too far");
  } else {
    Serial.print(told.RangeMilliMeter);
    Serial.println(" mm");
  }
}
