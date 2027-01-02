#include <Adafruit_Sensor.h>
#include <Adafruit_HMC5883_U.h>
Adafruit_HMC5883_Unified compass(1);

void setup() {
  Serial.begin(115200);
  Serial.println(compass.begin() ? "found" : "nobody");
}

void loop() {
  sensors_event_t field;
  compass.getEvent(&field);
  float turn = atan2(field.magnetic.y, field.magnetic.x) * 180 / PI;
  Serial.print(turn < 0 ? turn + 360 : turn, 0);
  Serial.print(" degrees, ");
  Serial.println(field.magnetic.x, 1);
  delay(50);
}
