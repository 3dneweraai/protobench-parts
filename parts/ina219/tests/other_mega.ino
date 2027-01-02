#include <Wire.h>
#include <INA219_WE.h>
INA219_WE meter(0x40);

void setup() {
  Serial.begin(115200);
  Wire.begin();
  Serial.println(meter.init() ? "found" : "nobody");
  meter.setADCMode(INA219_SAMPLE_MODE_8);
  meter.setMeasureMode(INA219_TRIGGERED);
  meter.setPGain(INA219_PG_40);
}

void loop() {
  meter.startSingleMeasurement();
  Serial.print(meter.getBusVoltage_V());
  Serial.print(" V, ");
  Serial.print(meter.getCurrent_mA());
  Serial.print(" mA, ");
  Serial.println(meter.getOverflow() ? "too much" : "fits");
  delay(50);
}
