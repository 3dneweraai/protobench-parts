#include <Adafruit_AHTX0.h>
Adafruit_AHTX0 aht;

void setup() {
  Serial.begin(115200);
  Serial.println(aht.begin() ? "found" : "nobody");
}

void loop() {
  sensors_event_t humidity, temp;
  aht.getEvent(&humidity, &temp);
  Serial.print(temp.temperature);
  Serial.print(" C, ");
  Serial.print(humidity.relative_humidity);
  Serial.println(" %");
  delay(100);
}
