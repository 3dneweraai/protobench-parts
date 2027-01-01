#include <Adafruit_BME280.h>
Adafruit_BME280 bme;

void setup() {
  Serial.begin(115200);
  Serial.println(bme.begin(0x76) ? "found" : "nobody");
}

void loop() {
  Serial.print(bme.readTemperature());
  Serial.print(" C, ");
  Serial.print(bme.readHumidity());
  Serial.print(" %, ");
  Serial.print(bme.readPressure() / 100);
  Serial.println(" hPa");
  delay(200);
}
