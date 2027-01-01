#include <Adafruit_BME280.h>
Adafruit_BME280 bme;

void setup() {
  Serial.begin(9600);
  bme.begin(0x76);
}

void loop() {
  Serial.print(bme.readTemperature());
  Serial.print(" C  ");
  Serial.print(bme.readHumidity());
  Serial.print(" %  ");
  Serial.println(bme.readPressure() / 100);
  delay(1000);
}
