#include <DHT.h>
DHT sensor(2, DHT11);

void setup() {
  Serial.begin(9600);
  sensor.begin();
}

void loop() {
  delay(2000);
  Serial.println(sensor.readTemperature());
}
