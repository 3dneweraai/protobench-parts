#include <Wire.h>
#include <AHT20.h>
AHT20 aht;

void setup() {
  Serial.begin(115200);
  Wire.begin();
  Serial.println(aht.begin() ? "found" : "nobody");
}

void loop() {
  Serial.print(aht.getTemperature());
  Serial.print(" C, ");
  Serial.print(aht.getHumidity());
  Serial.println(" %");
  delay(100);
}
