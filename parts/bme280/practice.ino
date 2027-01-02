#include <Adafruit_BME280.h>
Adafruit_BME280 bme;

void setup() {
  Serial.begin(9600);
  bme.begin(0x76);
}

void loop() {
  Serial.println(bme.readTemperature());
  Serial.println(bme.readHumidity());
  Serial.println(bme.readPressure() / 100);
  delay(1000);
}
