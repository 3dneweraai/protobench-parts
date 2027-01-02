#include <Adafruit_HMC5883_U.h>
Adafruit_HMC5883_Unified compass(1);

void setup() {
  Serial.begin(9600);
  compass.begin();
}

void loop() {
  sensors_event_t e;
  compass.getEvent(&e);
  float t = atan2(e.magnetic.y, e.magnetic.x);
  Serial.println(t * 57.3);
  delay(250);
}
