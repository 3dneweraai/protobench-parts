#include <Wire.h>
#include <SparkFunHTU21D.h>
HTU21D htu;

void setup() {
  Serial.begin(115200);
  htu.begin();
  // As finely as 11 bits each, which is faster.
  htu.setResolution(USER_REGISTER_RESOLUTION_RH11_TEMP11);
}

void loop() {
  Serial.print(htu.readTemperature(), 1);
  Serial.print(" C, ");
  Serial.print(htu.readHumidity(), 1);
  Serial.println(" %");
  delay(50);
}
