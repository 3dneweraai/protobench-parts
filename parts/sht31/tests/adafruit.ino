#include <Adafruit_SHT31.h>
Adafruit_SHT31 sht;

void setup() {
  Serial.begin(115200);
  Serial.println(sht.begin(0x44) ? "found" : "nobody");
  sht.heater(true);
  Serial.println(sht.isHeaterEnabled() ? "it heats" : "it is cold");
  sht.heater(false);
  Serial.println(sht.isHeaterEnabled() ? "it heats" : "it is cold");
}

void loop() {
  Serial.print(sht.readTemperature());
  Serial.print(" C, ");
  Serial.print(sht.readHumidity());
  Serial.println(" %");
  delay(100);
}
