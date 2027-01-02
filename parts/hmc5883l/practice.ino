#include <Adafruit_Sensor.h>
#include <Adafruit_HMC5883_U.h>
Adafruit_HMC5883_Unified compass(1);

void setup() {
  Serial.begin(9600);
  compass.begin();
}

void loop() {
  sensors_event_t field;
  compass.getEvent(&field);
  float turn = atan2(field.magnetic.y, field.magnetic.x);
  Serial.println(turn * 57.3);
  delay(250);
}
