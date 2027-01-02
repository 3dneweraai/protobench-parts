#include <Wire.h>
#include <SHT31.h>
SHT31 sht(0x44);

void setup() {
  Serial.begin(115200);
  Wire.begin();
  Serial.println(sht.begin() ? "found" : "nobody");
}

void loop() {
  // Slowly, with the check of each number.
  if (!sht.read(false)) Serial.println("no reading");
  Serial.print(sht.getTemperature(), 1);
  Serial.print(" C, ");
  Serial.print(sht.getHumidity(), 1);
  Serial.println(" %");
  delay(100);
}
