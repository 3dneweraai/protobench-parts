#include <GyverBME280.h>
GyverBME280 bme;

void setup() {
  Serial.begin(115200);
  // It follows slowly otherwise, over some twenty seconds.
  bme.setFilter(FILTER_DISABLE);
  Serial.println(bme.begin() ? "found" : "nobody");
}

void loop() {
  Serial.print(bme.readTemperature());
  Serial.print(" C, ");
  Serial.print(bme.readHumidity());
  Serial.print(" %, ");
  Serial.println(pressureToAltitude(bme.readPressure()));
  delay(200);
}
