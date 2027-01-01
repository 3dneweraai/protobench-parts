#include <DHT.h>
DHT sensor(2, DHT22);

void setup() {
  Serial.begin(9600);
  sensor.begin();
}

void loop() {
  delay(2000);
  Serial.println(sensor.readHumidity());
}
