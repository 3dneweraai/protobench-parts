#include <RTClib.h>
RTC_DS1307 rtc;

void setup() {
  Serial.begin(9600);
  rtc.begin();
}

void loop() {
  Serial.println(rtc.now().timestamp());
  delay(1000);
}
