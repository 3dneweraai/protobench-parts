#include <Adafruit_INA219.h>
Adafruit_INA219 meter;

void setup() {
  Serial.begin(9600);
  meter.begin();
}

void loop() {
  Serial.print(meter.getBusVoltage_V());
  Serial.print(" V  ");
  Serial.print(meter.getCurrent_mA());
  Serial.println(" mA");
  delay(500);
}
