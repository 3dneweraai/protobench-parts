#include <Adafruit_ADS1X15.h>
Adafruit_ADS1115 ads;

void setup() {
  Serial.begin(115200);
  Serial.println(ads.begin() ? "found" : "nobody");
}

void loop() {
  Serial.print(ads.computeVolts(ads.readADC_SingleEnded(0)), 3);
  Serial.print(" V, ");
  Serial.print(ads.computeVolts(ads.readADC_Differential_0_1()), 3);
  Serial.println(" V apart");
  delay(50);
}
