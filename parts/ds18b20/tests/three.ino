#include <DallasTemperature.h>
#include <OneWire.h>

OneWire wire(2);
DallasTemperature sensors(&wire);

void setup() {
  Serial.begin(9600);
  sensors.begin();
  Serial.print("found ");
  Serial.println(sensors.getDeviceCount());
}

void loop() {
  sensors.requestTemperatures();
  for (int n = 0; n < sensors.getDeviceCount(); n++) {
    Serial.print(sensors.getTempCByIndex(n));
    Serial.print(" ");
  }
  Serial.println();
}
