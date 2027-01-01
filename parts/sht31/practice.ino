#include <Adafruit_SHT31.h>
Adafruit_SHT31 sht;

void setup() {
  Serial.begin(9600);
  sht.begin(0x44);
}

void loop() {
  Serial.print(sht.readTemperature());
  Serial.print(" C  ");
  Serial.println(sht.readHumidity());
  delay(1000);
}
