#include <QMC5883LCompass.h>
QMC5883LCompass compass;

void setup() {
  Serial.begin(9600);
  compass.init();
}

void loop() {
  compass.read();
  float turn = atan2(compass.getY(),
                     compass.getX());
  Serial.println(turn * 57.3);
  delay(250);
}
