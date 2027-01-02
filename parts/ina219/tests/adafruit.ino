#include <Adafruit_INA219.h>
Adafruit_INA219 meter;

void setup() {
  Serial.begin(115200);
  Serial.println(meter.begin() ? "found" : "nobody");
}

void loop() {
  Serial.print(meter.getBusVoltage_V());
  Serial.print(" V, ");
  Serial.print(meter.getCurrent_mA());
  Serial.print(" mA, ");
  Serial.print(meter.getPower_mW());
  Serial.println(" mW");
  delay(50);
}
