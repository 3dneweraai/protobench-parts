#include <GyverBME280.h>
GyverBME280 bmp;

void setup() {
  Serial.begin(115200);
  // It follows slowly otherwise.
  bmp.setFilter(FILTER_DISABLE);
  bmp.setMode(FORCED_MODE);
  Serial.println(bmp.begin(0x77) ? "found" : "nobody");
}

void loop() {
  bmp.oneMeasurement();
  while (bmp.isMeasuring()) {}
  Serial.print(bmp.readTemperature());
  Serial.print(" C, ");
  Serial.print(pressureToMmHg(bmp.readPressure()));
  Serial.println(" mmHg");
  delay(100);
}
