#include <Adafruit_ADS1X15.h>
Adafruit_ADS1115 ads;

void setup() {
  Serial.begin(9600);
  ads.begin();
}

void loop() {
  int16_t read = ads.readADC_SingleEnded(0);
  Serial.println(ads.computeVolts(read), 4);
  delay(500);
}
