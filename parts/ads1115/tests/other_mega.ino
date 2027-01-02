#include <ADS1X15.h>
ADS1115 ads(0x49);
volatile bool is_there = false;

void measured() { is_there = true; }

void setup() {
  Serial.begin(115200);
  pinMode(2, INPUT_PULLUP);
  attachInterrupt(digitalPinToInterrupt(2), measured, FALLING);
  Wire.begin();
  Serial.println(ads.begin() ? "found" : "nobody");
  ads.setGain(1);
  ads.setDataRate(7);
  // So its leg tells of every measure.
  ads.setComparatorThresholdHigh(0x8000);
  ads.setComparatorThresholdLow(0x0000);
  ads.setComparatorQueConvert(0);
  ads.setMode(0);
  ads.requestADC(3);
}

void loop() {
  static int count = 0;
  if (!is_there) return;
  is_there = false;
  if (++count % 86) return;
  Serial.print(millis());
  Serial.print(" ms, ");
  Serial.println(ads.toVoltage(ads.getValue()), 4);
}
